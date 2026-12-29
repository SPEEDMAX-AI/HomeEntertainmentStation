package com.speedtv.launcher.runtime.data.androidtv

import android.content.BroadcastReceiver
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.ResolveInfo
import android.os.Build
import com.speedtv.launcher.R
import com.speedtv.launcher.runtime.data.RuntimeDispatchers
import com.speedtv.launcher.runtime.domain.AsyncValue
import com.speedtv.launcher.runtime.domain.ProviderDescriptor
import com.speedtv.launcher.runtime.domain.ProviderError
import com.speedtv.launcher.runtime.domain.ProviderErrorReason
import com.speedtv.launcher.runtime.domain.model.AppIconModel
import com.speedtv.launcher.runtime.domain.model.LauncherApp
import com.speedtv.launcher.runtime.domain.providers.AppCatalog
import com.speedtv.launcher.runtime.domain.toProviderError
import java.util.concurrent.atomic.AtomicLong
import kotlinx.coroutines.channels.awaitClose
import kotlinx.coroutines.flow.callbackFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.withTimeout

class PackageManagerAppCatalog(
  context: Context,
  private val dispatchers: RuntimeDispatchers = RuntimeDispatchers.Default,
  private val queryTimeoutMs: Long = 2_500L,
  override val descriptor: ProviderDescriptor = ProviderDescriptor("package-manager-apps", 100, "Installed TV apps"),
  private val timeSource: () -> Long = System::currentTimeMillis,
) : AppCatalog {
  private val appContext = context.applicationContext

  override fun observeApps() = callbackFlow {
    val generation = AtomicLong()
    fun refresh() {
      val requestGeneration = generation.incrementAndGet()
      launch(dispatchers.io) {
        val result = try {
          withTimeout(queryTimeoutMs) {
            AsyncValue.Success(queryApps(), descriptor.id, timeSource())
          }
        } catch (error: Exception) {
          if (error is kotlinx.coroutines.CancellationException && error !is kotlinx.coroutines.TimeoutCancellationException) throw error
          AsyncValue.Failure(error.toProviderError())
        }
        if (generation.get() == requestGeneration) trySend(result)
      }
    }

    val receiver = object : BroadcastReceiver() {
      override fun onReceive(context: Context?, intent: Intent?) = refresh()
    }
    val registered = try {
      val filter = IntentFilter().apply {
        addAction(Intent.ACTION_PACKAGE_ADDED)
        addAction(Intent.ACTION_PACKAGE_REMOVED)
        addAction(Intent.ACTION_PACKAGE_CHANGED)
        addDataScheme("package")
      }
      if (Build.VERSION.SDK_INT >= 33) {
        appContext.registerReceiver(receiver, filter, Context.RECEIVER_EXPORTED)
      } else {
        @Suppress("DEPRECATION") appContext.registerReceiver(receiver, filter)
      }
      true
    } catch (error: Exception) {
      trySend(AsyncValue.Failure(error.toProviderError()))
      false
    }

    trySend(AsyncValue.Loading())
    refresh()
    awaitClose {
      if (registered) appContext.unregisterReceiver(receiver)
    }
  }

  private fun queryApps(): List<LauncherApp> = appContext.packageManager.queryLeanbackActivities()
    .mapNotNull { it.toLauncherApp() }
    .distinctBy { it.id }
    .sortedWith(compareBy<LauncherApp> { it.name.lowercase() }.thenBy { it.id })

  private fun ResolveInfo.toLauncherApp(): LauncherApp? {
    val activity = activityInfo ?: return null
    val packageName = activity.packageName ?: return null
    val activityName = activity.name ?: return null
    if (packageName == appContext.packageName || !activity.enabled || !activity.applicationInfo.enabled || !activity.exported) {
      return null
    }
    val component = ComponentName(packageName, activityName)
    val label = try {
      loadLabel(appContext.packageManager).toString().takeIf { it.isNotBlank() } ?: packageName
    } catch (_: Exception) {
      packageName
    }
    return LauncherApp(
      id = component.flattenToString(),
      name = label,
      icon = AppIconModel.Resource(R.drawable.ic_app_generic),
      brandColorArgb = 0xFF73A7FFL,
      iconUri = activity.iconResourceUri(packageName),
      packageName = packageName,
      activityName = activityName,
    )
  }

  private fun android.content.pm.ActivityInfo.iconResourceUri(packageName: String): String? =
    if (icon != 0) "android.resource://$packageName/$icon" else null
}
