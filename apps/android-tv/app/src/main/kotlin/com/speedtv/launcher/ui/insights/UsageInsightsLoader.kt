package com.speedtv.launcher.ui.insights

import android.app.AppOpsManager
import android.app.usage.UsageEvents
import android.app.usage.UsageStatsManager
import android.content.Context
import android.content.Intent
import android.os.Process
import android.provider.Settings
import java.util.Locale
import java.util.TimeZone
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/** Maximum number of entries in [UsageInsights.topApps] (spec allows 5–8). */
const val USAGE_INSIGHTS_TOP_APP_LIMIT: Int = UsageAggregator.DEFAULT_TOP_APP_LIMIT

/**
 * True when Usage Access is granted to this app. Uses AppOps `OPSTR_GET_USAGE_STATS`
 * for our own uid; `MODE_DEFAULT` is intentionally treated as not granted.
 */
fun hasUsageAccess(context: Context): Boolean {
  val appOps = context.getSystemService(Context.APP_OPS_SERVICE) as? AppOpsManager ?: return false
  val mode = try {
    // checkOpNoThrow(String, int, String) exists since API 19 and is still the non-deprecated
    // variant on API 36 (the "unsafe" overload is the one that was deprecated).
    @Suppress("DEPRECATION")
    appOps.checkOpNoThrow(AppOpsManager.OPSTR_GET_USAGE_STATS, Process.myUid(), context.packageName)
  } catch (_: SecurityException) {
    AppOpsManager.MODE_ERRORED
  }
  return mode == AppOpsManager.MODE_ALLOWED
}

/** Intent for the system Usage Access screen. Launch it from an Activity (or add NEW_TASK). */
fun usageAccessSettingsIntent(): Intent = Intent(Settings.ACTION_USAGE_ACCESS_SETTINGS)

/**
 * Loads [UsageInsights] from [UsageStatsManager.queryEvents] over the last 7 local calendar
 * days (today plus the previous 6 days, from local midnight). Runs on [Dispatchers.IO].
 *
 * - Missing Usage Access returns [UsageInsights.empty] with `hasPermission = false`.
 * - Foreground sessions are reconstructed from ACTIVITY_RESUMED / ACTIVITY_PAUSED /
 *   ACTIVITY_STOPPED (the resumed/paused constants share their values with the legacy
 *   MOVE_TO_FOREGROUND / MOVE_TO_BACKGROUND on pre-Android-10 devices).
 * - The launcher's own package is excluded from every total, hourly bucket, day bucket and
 *   top-app entry, so screen time reflects time spent in other apps.
 * - App labels come from PackageManager; unknown packages fall back to the package name.
 */
suspend fun loadUsageInsights(context: Context): UsageInsights = withContext(Dispatchers.IO) {
  val appContext = context.applicationContext
  if (!hasUsageAccess(appContext)) {
    return@withContext UsageInsights.empty(hasPermission = false)
  }

  val manager = appContext.getSystemService(Context.USAGE_STATS_SERVICE) as? UsageStatsManager
    ?: return@withContext UsageInsights.empty(hasPermission = true)

  val nowMs = System.currentTimeMillis()
  val timeZone = TimeZone.getDefault()
  val locale = Locale.getDefault()
  val windowStartMs = UsageAggregator.windowStartMs(nowMs, timeZone)

  val events = ArrayList<UsageEvent>()
  try {
    val usageEvents = manager.queryEvents(windowStartMs, nowMs)
    if (usageEvents != null) {
      val event = UsageEvents.Event()
      while (usageEvents.hasNextEvent()) {
        usageEvents.getNextEvent(event)
        val type = when (event.eventType) {
          UsageEvents.Event.ACTIVITY_RESUMED -> UsageEventType.RESUMED
          UsageEvents.Event.ACTIVITY_PAUSED -> UsageEventType.PAUSED
          UsageEvents.Event.ACTIVITY_STOPPED -> UsageEventType.STOPPED
          else -> continue
        }
        val packageName = event.packageName ?: continue
        events += UsageEvent(packageName = packageName, type = type, timestampMs = event.timeStamp)
      }
    }
  } catch (_: SecurityException) {
    // Permission was revoked between the check and the query.
    return@withContext UsageInsights.empty(hasPermission = false)
  } catch (_: RuntimeException) {
    // Some OEM builds throw from queryEvents (e.g. RemoteException wrapped in a runtime
    // exception). Treat as "no data yet" rather than prompting for permission that is granted.
    return@withContext UsageInsights.empty(hasPermission = true)
  }

  val launcherPackage = appContext.packageName
  val sessions = UsageAggregator.sessionsFromEvents(events, nowMs, windowStartMs)
  val aggregate = UsageAggregator.aggregate(
    sessions = sessions,
    nowMs = nowMs,
    timeZone = timeZone,
    locale = locale,
    excludedPackages = setOf(launcherPackage),
    topAppLimit = USAGE_INSIGHTS_TOP_APP_LIMIT,
  )
  val labels = resolveAppLabels(appContext, aggregate.appTotalsTodayMs.keys)

  UsageInsights(
    hasPermission = true,
    todayTotalMs = aggregate.todayTotalMs,
    hourlyTodayMs = aggregate.hourlyTodayMs,
    last7Days = aggregate.last7Days,
    topApps = aggregate.appTotalsTodayMs.map { (packageName, totalMs) ->
      AppUsage(
        packageName = packageName,
        label = labels[packageName] ?: packageName,
        totalMs = totalMs,
      )
    },
  )
}

private fun resolveAppLabels(context: Context, packageNames: Collection<String>): Map<String, String> {
  if (packageNames.isEmpty()) return emptyMap()
  val packageManager = context.packageManager
  return packageNames.associateWith { packageName ->
    runCatching {
      val info = packageManager.getApplicationInfo(packageName, 0)
      packageManager.getApplicationLabel(info).toString().takeIf { it.isNotBlank() }
    }.getOrNull() ?: packageName
  }
}
