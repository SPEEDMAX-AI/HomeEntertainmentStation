package com.speedtv.launcher.runtime.data.androidtv

import android.app.AppOpsManager
import android.content.ActivityNotFoundException
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.os.Process
import com.speedtv.launcher.AppVisibility
import com.speedtv.launcher.runtime.data.watchingapi.D1ErrorCode
import com.speedtv.launcher.runtime.data.watchingapi.D1ExecuteResult
import com.speedtv.launcher.runtime.data.watchingapi.D1ExtraValue
import com.speedtv.launcher.runtime.data.watchingapi.D1OpenIntent
import com.speedtv.launcher.runtime.data.watchingapi.D1StepExecutor
import java.net.URISyntaxException

/** Outcome of resolving and starting one Android intent. */
internal sealed interface IntentStartResult {
  data object Started : IntentStartResult
  data class Failure(val code: String, val message: String) : IntentStartResult
}

/**
 * Resolves [intent], pins the matched activity so the start survives later resolution changes,
 * and starts it with `NEW_TASK` (callers hold an application context). Shared by Watch Next row
 * playback and by `/d1/execute`, so both launch the same way.
 */
internal fun startResolvedIntent(context: Context, intent: Intent): IntentStartResult {
  val resolved = if (Build.VERSION.SDK_INT >= 33) {
    context.packageManager.resolveActivity(
      intent,
      PackageManager.ResolveInfoFlags.of(PackageManager.MATCH_DEFAULT_ONLY.toLong()),
    )
  } else {
    @Suppress("DEPRECATION") context.packageManager.resolveActivity(intent, PackageManager.MATCH_DEFAULT_ONLY)
  } ?: return IntentStartResult.Failure(D1ErrorCode.INTENT_UNRESOLVED, "No activity matched the intent")

  if (intent.component == null) {
    val activity = resolved.activityInfo
      ?: return IntentStartResult.Failure(D1ErrorCode.INTENT_UNRESOLVED, "Matched activity is unavailable")
    intent.component = ComponentName(activity.packageName, activity.name)
  }
  intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
  return try {
    context.startActivity(intent)
    IntentStartResult.Started
  } catch (_: ActivityNotFoundException) {
    IntentStartResult.Failure(D1ErrorCode.INTENT_UNRESOLVED, "Activity is no longer available")
  } catch (error: Exception) {
    IntentStartResult.Failure(D1ErrorCode.EXECUTION_FAILED, error.toString())
  }
}

/**
 * Android end of `/d1/execute`: turns an `open_intent` step (§2.4.3(2) of the device protocol)
 * into a real `startActivity`. `uri` may be a deep link, an `intent:#Intent;...` URI, or empty
 * (the `onFailure` fallback that only names a `package` to open).
 */
class IntentStepExecutor(context: Context) : D1StepExecutor {
  private val appContext = context.applicationContext

  override fun executeOpenIntent(request: D1OpenIntent): D1ExecuteResult {
    if (!canStartActivityFromBackground()) {
      // Android aborts background activity starts (BAL) without throwing; claiming success here
      // would tell the hub a deeplink played when nothing happened.
      return D1ExecuteResult.failed(
        D1ErrorCode.BACKGROUND_BLOCKED,
        "Launcher is not on screen; grant Display over other apps to start apps in the background",
      )
    }
    val intent = try {
      buildIntent(request)
    } catch (_: URISyntaxException) {
      return D1ExecuteResult.failed(D1ErrorCode.INVALID_INTENT, "Intent URI could not be parsed")
    } catch (error: Exception) {
      return D1ExecuteResult.failed(D1ErrorCode.INVALID_INTENT, error.message ?: "Intent could not be built")
    } ?: return D1ExecuteResult.failed(D1ErrorCode.INTENT_UNRESOLVED, "No launchable activity on this device")

    return when (val started = startResolvedIntent(appContext, intent)) {
      IntentStartResult.Started -> D1ExecuteResult.succeeded()
      is IntentStartResult.Failure -> D1ExecuteResult.failed(started.code, started.message)
    }
  }

  /**
   * Background activity starts are allowed while one of our activities is visible, or when the
   * launcher holds the "Display over other apps" app-op — the documented BAL exemption.
   */
  private fun canStartActivityFromBackground(): Boolean {
    if (AppVisibility.hasResumedActivity) return true
    val appOps = appContext.getSystemService(AppOpsManager::class.java) ?: return false
    val mode = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
      appOps.unsafeCheckOpNoThrow(AppOpsManager.OPSTR_SYSTEM_ALERT_WINDOW, Process.myUid(), appContext.packageName)
    } else {
      @Suppress("DEPRECATION")
      appOps.checkOpNoThrow(AppOpsManager.OPSTR_SYSTEM_ALERT_WINDOW, Process.myUid(), appContext.packageName)
    }
    return mode == AppOpsManager.MODE_ALLOWED
  }

  private fun buildIntent(request: D1OpenIntent): Intent? {
    val uri = request.uri.trim()
    val intent = when {
      uri.isEmpty() -> {
        val pkg = request.packageName?.trim().orEmpty()
        if (pkg.isEmpty()) return null
        appContext.packageManager.getLeanbackLaunchIntentForPackage(pkg)
          ?: appContext.packageManager.getLaunchIntentForPackage(pkg)
          ?: return null
      }
      uri.startsWith("intent:", ignoreCase = true) || uri.contains("#Intent;", ignoreCase = true) ->
        Intent.parseUri(uri, Intent.URI_INTENT_SCHEME)
      else -> Intent(Intent.ACTION_VIEW, Uri.parse(uri))
    }
    request.packageName?.trim()?.takeIf { it.isNotEmpty() }?.let { pkg ->
      if (intent.component == null) intent.setPackage(pkg)
    }
    request.component?.trim()?.takeIf { it.isNotEmpty() }?.let { component ->
      val parsed = ComponentName.unflattenFromString(component) ?: return null
      intent.component = parsed
    }
    request.extras.forEach { (key, value) ->
      when (value) {
        is D1ExtraValue.Text -> intent.putExtra(key, value.value)
        is D1ExtraValue.Flag -> intent.putExtra(key, value.value)
        is D1ExtraValue.Number -> putNumberExtra(intent, key, value.value)
      }
    }
    return intent
  }

  /** JSON numbers arrive as Double; whole values in Int range become Int so typed extras work. */
  private fun putNumberExtra(intent: Intent, key: String, value: Double) {
    val whole = value == Math.floor(value) && !value.isInfinite()
    if (whole && value >= Int.MIN_VALUE.toDouble() && value <= Int.MAX_VALUE.toDouble()) {
      intent.putExtra(key, value.toInt())
    } else {
      intent.putExtra(key, value)
    }
  }
}
