package com.speedtv.launcher.ui.insights

/**
 * One calendar day in the local timezone (oldest first in [UsageInsights.last7Days]).
 *
 * @property label short localized weekday name, e.g. "Mon"
 * @property epochDay days since 1970-01-01 in local time (unique per calendar day, DST safe)
 * @property totalMs foreground time across non-excluded apps on that day
 */
data class DayUsage(
  val label: String,
  val epochDay: Long,
  val totalMs: Long,
)

/**
 * One app's usage for today (local timezone).
 *
 * @property packageName Android package name
 * @property label user-visible application label resolved through PackageManager (falls back to packageName)
 * @property totalMs foreground time today
 */
data class AppUsage(
  val packageName: String,
  val label: String,
  val totalMs: Long,
)

/**
 * Screen-time snapshot for the Speed TV launcher.
 *
 * The launcher's own package is excluded consistently from every total
 * ([todayTotalMs], [hourlyTodayMs], [last7Days] and [topApps]), so "screen time"
 * means time spent in other apps rather than time spent on the home screen.
 *
 * @property hasPermission whether Usage Access (AppOps OPSTR_GET_USAGE_STATS) is granted
 * @property todayTotalMs foreground time today; equals `hourlyTodayMs.sum()`
 * @property hourlyTodayMs 24 buckets (index 0 = 00:00–00:59 local time), today only
 * @property last7Days 7 calendar days, oldest first, today last (empty when unavailable)
 * @property topApps today's most-used apps, descending, launcher excluded
 */
data class UsageInsights(
  val hasPermission: Boolean,
  val todayTotalMs: Long,
  val hourlyTodayMs: List<Long>,
  val last7Days: List<DayUsage>,
  val topApps: List<AppUsage>,
) {
  companion object {
    const val HOURS_PER_DAY = 24
    const val HISTORY_DAYS = 7

    /** Zero/empty snapshot. Used when permission is missing or while data is unavailable. */
    fun empty(hasPermission: Boolean): UsageInsights = UsageInsights(
      hasPermission = hasPermission,
      todayTotalMs = 0L,
      hourlyTodayMs = List(HOURS_PER_DAY) { 0L },
      last7Days = emptyList(),
      topApps = emptyList(),
    )
  }
}

/**
 * Compact duration for cards and lists: "0m", "<1m", "42m", "2h", "2h 14m".
 * Negative input is treated as zero. Values are rounded down to whole minutes.
 */
fun formatUsageDuration(totalMs: Long): String {
  if (totalMs <= 0L) return "0m"
  if (totalMs < 60_000L) return "<1m"
  val totalMinutes = totalMs / 60_000L
  val hours = totalMinutes / 60L
  val minutes = totalMinutes % 60L
  return when {
    hours <= 0L -> "${minutes}m"
    minutes == 0L -> "${hours}h"
    else -> "${hours}h ${minutes}m"
  }
}

/** Always shows both units when hours > 0: "0m", "<1m", "42m", "2h 0m", "2h 5m". For chart labels. */
fun formatUsageDurationWithMinutes(totalMs: Long): String {
  if (totalMs <= 0L) return "0m"
  if (totalMs < 60_000L) return "<1m"
  val totalMinutes = totalMs / 60_000L
  val hours = totalMinutes / 60L
  val minutes = totalMinutes % 60L
  return if (hours <= 0L) "${minutes}m" else "${hours}h ${minutes}m"
}
