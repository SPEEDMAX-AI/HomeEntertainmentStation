package com.speedtv.launcher.ui.insights

import java.text.DateFormatSymbols
import java.util.Locale
import java.util.TimeZone

/** Android-free event kinds fed to [UsageAggregator.sessionsFromEvents]. */
internal enum class UsageEventType { RESUMED, PAUSED, STOPPED }

/** Android-free foreground event (mirrors UsageEvents.Event after mapping). */
internal data class UsageEvent(
  val packageName: String,
  val type: UsageEventType,
  val timestampMs: Long,
)

/** A closed foreground interval [startMs, endMs) for one package. */
internal data class ForegroundSession(
  val packageName: String,
  val startMs: Long,
  val endMs: Long,
)

/** Result of pure aggregation. [appTotalsTodayMs] is ordered by total descending, then package name. */
internal data class UsageAggregate(
  val todayTotalMs: Long,
  val hourlyTodayMs: List<Long>,
  val last7Days: List<DayUsage>,
  val appTotalsTodayMs: Map<String, Long>,
)

/**
 * Pure, Android-free aggregation for Usage Insights. Everything here is deterministic for a
 * given event list, `nowMs`, [TimeZone] and [Locale], so it is unit-testable on the JVM.
 *
 * Rules:
 * - A foreground session starts on RESUMED and ends on the same package's PAUSED/STOPPED,
 *   on another package's RESUMED (A is closed at B's event time), or at `nowMs` if still active.
 * - Sessions are clipped to the 7 local calendar days ending today and to `nowMs`.
 * - Excluded packages (the launcher) are removed before any bucketing, so totals, hourly,
 *   daily and app totals are always consistent with each other.
 * - Buckets are local-time hours; a repeated DST hour merges into the same hour bucket.
 */
internal object UsageAggregator {
  const val HOUR_MS = 60L * 60L * 1000L
  const val DAY_MS = 24L * HOUR_MS
  const val HISTORY_DAYS = UsageInsights.HISTORY_DAYS
  const val DEFAULT_TOP_APP_LIMIT = 6

  /**
   * Converts a chronological event stream into closed foreground sessions.
   * Events after `nowMs` are ignored. Same-timestamp events keep their input order.
   */
  fun sessionsFromEvents(
    events: List<UsageEvent>,
    nowMs: Long,
    windowStartMs: Long,
  ): List<ForegroundSession> {
    val sorted = events
      .filter { it.timestampMs <= nowMs }
      .sortedBy { it.timestampMs }
    val sessions = ArrayList<ForegroundSession>()
    var activePackage: String? = null
    var activeStartMs = 0L

    fun closeActive(endMs: Long) {
      val pkg = activePackage ?: return
      val end = endMs.coerceAtMost(nowMs)
      if (pkg.isNotBlank() && end > activeStartMs) {
        sessions += ForegroundSession(pkg, activeStartMs, end)
      }
      activePackage = null
    }

    for (event in sorted) {
      if (event.packageName.isBlank()) continue
      when (event.type) {
        UsageEventType.RESUMED -> {
          if (activePackage == event.packageName) continue
          // Switching straight from A to B without a PAUSED for A: close A at B's start.
          closeActive(event.timestampMs)
          activePackage = event.packageName
          activeStartMs = event.timestampMs
        }
        UsageEventType.PAUSED, UsageEventType.STOPPED -> {
          if (activePackage == event.packageName) closeActive(event.timestampMs)
        }
      }
    }
    // Still in foreground at "now": close at nowMs.
    closeActive(nowMs)

    // Sessions entirely before the query window can never contribute; drop them early.
    return if (windowStartMs > 0L) sessions.filter { it.endMs > windowStartMs } else sessions
  }

  /**
   * Aggregates [sessions] into today's hourly buckets, the last 7 local days and today's per-app
   * totals. [excludedPackages] (the launcher) is dropped before any bucketing.
   */
  fun aggregate(
    sessions: List<ForegroundSession>,
    nowMs: Long,
    timeZone: TimeZone = TimeZone.getDefault(),
    locale: Locale = Locale.getDefault(),
    excludedPackages: Set<String> = emptySet(),
    topAppLimit: Int = DEFAULT_TOP_APP_LIMIT,
  ): UsageAggregate {
    val today = epochDayAt(nowMs, timeZone)
    val firstDay = today - (HISTORY_DAYS - 1)
    val windowStartMs = startOfEpochDay(firstDay, timeZone)

    val hourly = LongArray(UsageInsights.HOURS_PER_DAY)
    val daily = LongArray(HISTORY_DAYS)
    val appTotals = HashMap<String, Long>()

    for (session in sessions) {
      if (session.packageName.isBlank() || session.packageName in excludedPackages) continue
      val start = maxOf(session.startMs, windowStartMs)
      val end = minOf(session.endMs, nowMs)
      if (end <= start) continue

      var cursor = start
      while (cursor < end) {
        val offset = timeZone.getOffset(cursor)
        val local = cursor + offset
        // Next local hour boundary, converted back to an instant with the current offset.
        var nextBoundary = (Math.floorDiv(local, HOUR_MS) + 1L) * HOUR_MS - offset
        if (nextBoundary <= cursor) nextBoundary = cursor + HOUR_MS
        val chunkEnd = minOf(end, nextBoundary)
        val duration = chunkEnd - cursor
        val localChunk = cursor + offset
        val epochDay = Math.floorDiv(localChunk, DAY_MS)
        if (epochDay in firstDay..today) {
          daily[(epochDay - firstDay).toInt()] += duration
          if (epochDay == today) {
            val hour = (Math.floorMod(localChunk, DAY_MS) / HOUR_MS).toInt().coerceIn(0, 23)
            hourly[hour] += duration
            appTotals.merge(session.packageName, duration, Long::plus)
          }
        }
        cursor = chunkEnd
      }
    }

    val days = (0 until HISTORY_DAYS).map { index ->
      val epochDay = firstDay + index
      DayUsage(
        label = weekdayLabel(epochDay, locale),
        epochDay = epochDay,
        totalMs = daily[index],
      )
    }
    val topApps = appTotals.entries
      .sortedWith(
        compareByDescending<Map.Entry<String, Long>> { it.value }
          .thenBy { it.key },
      )
      .take(topAppLimit.coerceAtLeast(0))
      .associate { it.key to it.value }

    return UsageAggregate(
      todayTotalMs = hourly.sum(),
      hourlyTodayMs = hourly.toList(),
      last7Days = days,
      appTotalsTodayMs = topApps,
    )
  }

  /** Start (local midnight) of the first day in the 7-day window that contains [nowMs]. */
  fun windowStartMs(
    nowMs: Long,
    timeZone: TimeZone = TimeZone.getDefault(),
    days: Int = HISTORY_DAYS,
  ): Long {
    val today = epochDayAt(nowMs, timeZone)
    return startOfEpochDay(today - (days.coerceAtLeast(1) - 1), timeZone)
  }

  /** Local calendar day (days since 1970-01-01) that contains [epochMs]. */
  fun epochDayAt(epochMs: Long, timeZone: TimeZone): Long {
    val offset = timeZone.getOffset(epochMs)
    return Math.floorDiv(epochMs + offset, DAY_MS)
  }

  /** First instant of the local calendar day [epochDay]. */
  fun startOfEpochDay(epochDay: Long, timeZone: TimeZone): Long {
    val localMidnight = epochDay * DAY_MS
    var guess = localMidnight - timeZone.getOffset(localMidnight)
    // Second pass converges across DST transitions that happen around midnight.
    repeat(2) { guess = localMidnight - timeZone.getOffset(guess) }
    return guess
  }

  /**
   * Short weekday label for an epoch day. 1970-01-01 (epoch day 0) was a Thursday, so
   * Monday-based index = floorMod(epochDay + 3, 7); Calendar's Sunday=1 index = index + 2 mod 7 + 1.
   */
  fun weekdayLabel(epochDay: Long, locale: Locale): String {
    val mondayIndex = Math.floorMod(epochDay + 3L, 7L).toInt()
    val calendarDayOfWeek = ((mondayIndex + 1) % 7) + 1
    // DateFormatSymbols(Locale) works on every supported API level (getInstance(Locale) needs API 24).
    val symbols = DateFormatSymbols(locale)
    return symbols.shortWeekdays.getOrNull(calendarDayOfWeek) ?: ""
  }
}
