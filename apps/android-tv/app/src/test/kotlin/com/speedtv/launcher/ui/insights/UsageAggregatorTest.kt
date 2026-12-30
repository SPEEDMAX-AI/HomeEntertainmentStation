package com.speedtv.launcher.ui.insights

import java.util.GregorianCalendar
import java.util.Locale
import java.util.TimeZone
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * JVM tests for the Android-free aggregation layer behind Usage Insights.
 * Fixed reference "now" is Tuesday 2026-12-29 12:00 UTC (epoch day 20816).
 */
class UsageAggregatorTest {
  private val utc: TimeZone = TimeZone.getTimeZone("UTC")
  private val now = utcAt(2026, 12, 29, 12, 0)
  private val windowStart = utcAt(2026, 12, 23, 0, 0)
  private val launcher = "com.speedtv.launcher"

  private fun utcAt(
    year: Int,
    month: Int,
    day: Int,
    hour: Int = 0,
    minute: Int = 0,
    second: Int = 0,
  ): Long = GregorianCalendar(utc, Locale.US).apply {
    clear()
    set(year, month - 1, day, hour, minute, second)
  }.timeInMillis

  /** Timestamp on December [day] 2026 at [hour]:[minute] UTC. */
  private fun dec(day: Int, hour: Int, minute: Int = 0): Long = utcAt(2026, 12, day, hour, minute)

  private fun event(packageName: String, type: UsageEventType, at: Long) =
    UsageEvent(packageName = packageName, type = type, timestampMs = at)

  private fun session(packageName: String, startMs: Long, endMs: Long) =
    ForegroundSession(packageName = packageName, startMs = startMs, endMs = endMs)

  private fun aggregate(
    sessions: List<ForegroundSession>,
    excluded: Set<String> = emptySet(),
    topAppLimit: Int = UsageAggregator.DEFAULT_TOP_APP_LIMIT,
    at: Long = now,
    timeZone: TimeZone = utc,
  ): UsageAggregate = UsageAggregator.aggregate(
    sessions = sessions,
    nowMs = at,
    timeZone = timeZone,
    locale = Locale.US,
    excludedPackages = excluded,
    topAppLimit = topAppLimit,
  )

  // ----- Event stream -> sessions -----

  @Test
  fun events_closeOnPaused_switchOnForeignResumed_stopAndCloseActiveAtNow() {
    val events = listOf(
      // Deliberately unsorted: the aggregator must sort chronologically.
      event("com.c", UsageEventType.STOPPED, dec(29, 11, 40)),
      event("com.d", UsageEventType.RESUMED, dec(29, 11, 50)),
      event("com.a", UsageEventType.RESUMED, dec(29, 10, 0)),
      event("com.c", UsageEventType.RESUMED, dec(29, 11, 20)),
      event("com.b", UsageEventType.PAUSED, dec(29, 11, 30)), // not the active package: ignored
      event("com.a", UsageEventType.PAUSED, dec(29, 10, 30)),
      event("com.b", UsageEventType.RESUMED, dec(29, 11, 0)),
      event("com.d", UsageEventType.RESUMED, dec(29, 11, 55)), // duplicate RESUMED: ignored
      event("com.other", UsageEventType.PAUSED, dec(29, 11, 58)), // never resumed: ignored
    )

    val sessions = UsageAggregator.sessionsFromEvents(events, now, windowStart)

    assertEquals(
      listOf(
        session("com.a", dec(29, 10, 0), dec(29, 10, 30)), // closed by PAUSED
        session("com.b", dec(29, 11, 0), dec(29, 11, 20)), // closed by com.c RESUMED (no PAUSED for b)
        session("com.c", dec(29, 11, 20), dec(29, 11, 40)), // closed by STOPPED
        session("com.d", dec(29, 11, 50), now), // still active: closed at now
      ),
      sessions,
    )
  }

  @Test
  fun events_activeSessionIsClosedAtNow_andStoppedClosesIt() {
    val stillActive = listOf(event("com.video", UsageEventType.RESUMED, dec(29, 8, 0)))
    assertEquals(
      listOf(session("com.video", dec(29, 8, 0), now)),
      UsageAggregator.sessionsFromEvents(stillActive, now, windowStart),
    )

    val stopped = listOf(
      event("com.video", UsageEventType.RESUMED, dec(29, 8, 0)),
      event("com.video", UsageEventType.STOPPED, dec(29, 8, 20)),
    )
    assertEquals(
      listOf(session("com.video", dec(29, 8, 0), dec(29, 8, 20))),
      UsageAggregator.sessionsFromEvents(stopped, now, windowStart),
    )
  }

  @Test
  fun events_samePackageResumedTwice_doesNotRestartSession_eventsAfterNowIgnored() {
    val events = listOf(
      event("com.a", UsageEventType.RESUMED, dec(29, 9, 0)),
      event("com.a", UsageEventType.RESUMED, dec(29, 9, 10)),
      event("com.a", UsageEventType.RESUMED, dec(29, 13, 0)), // after now: ignored
      event("com.a", UsageEventType.PAUSED, dec(29, 13, 30)), // after now: ignored
    )
    val sessions = UsageAggregator.sessionsFromEvents(events, now, windowStart)
    assertEquals(listOf(session("com.a", dec(29, 9, 0), now)), sessions)
  }

  @Test
  fun events_zeroLengthAndBlankPackages_areDropped() {
    val events = listOf(
      event("com.a", UsageEventType.RESUMED, dec(29, 9, 0)),
      event("com.a", UsageEventType.PAUSED, dec(29, 9, 0)),
      event("", UsageEventType.RESUMED, dec(29, 9, 5)),
      event("com.b", UsageEventType.RESUMED, dec(29, 9, 10)),
      event("com.b", UsageEventType.PAUSED, dec(29, 9, 30)),
    )
    assertEquals(
      listOf(session("com.b", dec(29, 9, 10), dec(29, 9, 30))),
      UsageAggregator.sessionsFromEvents(events, now, windowStart),
    )
  }

  // ----- Hourly / daily bucketing -----

  @Test
  fun sessionCrossingHours_splitsAcrossHourBuckets() {
    val result = aggregate(listOf(session("com.video", dec(29, 10, 30), dec(29, 12, 15))), at = dec(29, 12, 15))

    val hourly = result.hourlyTodayMs
    assertEquals(24, hourly.size)
    assertEquals(30L * 60_000L, hourly[10])
    assertEquals(60L * 60_000L, hourly[11])
    assertEquals(15L * 60_000L, hourly[12])
    assertEquals((0 until 24).filter { it !in 10..12 }.sumOf { hourly[it] }, 0L)
    assertEquals(105L * 60_000L, result.todayTotalMs)
    assertEquals(result.todayTotalMs, hourly.sum())
    assertEquals(105L * 60_000L, result.last7Days.last().totalMs)
    assertEquals(mapOf("com.video" to 105L * 60_000L), result.appTotalsTodayMs)
  }

  @Test
  fun sessionCrossingMidnight_splitsBetweenYesterdayAndToday() {
    val result = aggregate(
      listOf(session("com.video", dec(28, 23, 30), dec(29, 0, 45))),
    )

    val days = result.last7Days
    assertEquals(7, days.size)
    assertEquals(30L * 60_000L, days[5].totalMs) // yesterday
    assertEquals(45L * 60_000L, days[6].totalMs) // today
    assertEquals(45L * 60_000L, result.todayTotalMs)
    assertEquals(45L * 60_000L, result.hourlyTodayMs[0])
    assertEquals(0L, result.hourlyTodayMs[23])
    assertEquals(45L * 60_000L, result.appTotalsTodayMs["com.video"])
    assertEquals(days[6].epochDay - 1L, days[5].epochDay)
  }

  @Test
  fun sessionSpanningSeveralDays_fillsWholeIntermediateDays() {
    val result = aggregate(
      listOf(session("com.movie", dec(23, 23, 0), dec(25, 1, 0))),
    )

    val days = result.last7Days
    assertEquals(60L * 60_000L, days[0].totalMs) // Dec 23: 23:00–24:00
    assertEquals(24L * 60L * 60_000L, days[1].totalMs) // Dec 24: all day
    assertEquals(60L * 60_000L, days[2].totalMs) // Dec 25: 00:00–01:00
    assertEquals(0L, days[3].totalMs)
    assertEquals(0L, result.todayTotalMs)
    assertTrue(result.hourlyTodayMs.all { it == 0L })
    assertTrue(result.appTotalsTodayMs.isEmpty())
  }

  @Test
  fun sessionStartingBeforeWindow_isClippedToWindowStart() {
    val result = aggregate(
      listOf(
        session("com.a", dec(22, 23, 0), dec(23, 0, 30)), // starts before the window
        session("com.old", dec(22, 10, 0), dec(22, 11, 0)), // ends before the window: ignored
      ),
    )

    assertEquals(30L * 60_000L, result.last7Days.first().totalMs)
    assertEquals(20810L, result.last7Days.first().epochDay) // 2026-12-23
    assertEquals(0L, result.todayTotalMs)
    assertFalse(result.appTotalsTodayMs.containsKey("com.old"))
    assertFalse(result.appTotalsTodayMs.containsKey("com.a"))
  }

  @Test
  fun sessionExtendingPastNow_isClippedToNow() {
    val result = aggregate(
      listOf(session("com.a", dec(29, 11, 0), dec(29, 14, 0))),
    )
    assertEquals(60L * 60_000L, result.todayTotalMs)
    assertEquals(60L * 60_000L, result.hourlyTodayMs[11])
    assertTrue(result.hourlyTodayMs.drop(12).all { it == 0L })
  }

  // ----- Package exclusion -----

  @Test
  fun launcherPackage_isExcludedConsistentlyFromEveryTotal() {
    val sessions = listOf(
      session(launcher, dec(29, 9, 0), dec(29, 9, 30)),
      session("com.app", dec(29, 10, 0), dec(29, 10, 20)),
      session(launcher, dec(29, 10, 20), dec(29, 10, 40)),
    )

    val result = aggregate(sessions, excluded = setOf(launcher))

    assertEquals(20L * 60_000L, result.todayTotalMs)
    assertEquals(0L, result.hourlyTodayMs[9])
    assertEquals(20L * 60_000L, result.hourlyTodayMs[10])
    assertEquals(result.todayTotalMs, result.hourlyTodayMs.sum())
    assertEquals(20L * 60_000L, result.last7Days.last().totalMs)
    assertEquals(listOf("com.app"), result.appTotalsTodayMs.keys.toList())
    assertEquals(20L * 60_000L, result.appTotalsTodayMs["com.app"])
    assertFalse(result.appTotalsTodayMs.containsKey(launcher))

    // Sanity check: without the exclusion the launcher would dominate the totals.
    val unfiltered = aggregate(sessions)
    assertEquals(70L * 60_000L, unfiltered.todayTotalMs)
    assertEquals(launcher, unfiltered.appTotalsTodayMs.keys.first())
    assertEquals(50L * 60_000L, unfiltered.appTotalsTodayMs[launcher])
  }

  // ----- Top apps -----

  @Test
  fun topApps_areSortedByTotalDescending_thenPackageName_andLimited() {
    val sessions = listOf(
      session("com.a", dec(29, 1, 0), dec(29, 2, 0)), // 60m
      session("com.b", dec(29, 2, 0), dec(29, 4, 0)), // 120m
      session("com.c", dec(29, 4, 0), dec(29, 5, 0)), // 60m (ties with com.a)
      session("com.d", dec(29, 5, 0), dec(29, 5, 10)), // 10m
      session("com.e", dec(29, 5, 10), dec(29, 5, 15)), // 5m
      session("com.f", dec(29, 5, 15), dec(29, 5, 16)), // 1m
    )

    val result = aggregate(sessions, topAppLimit = 5)

    assertEquals(
      listOf("com.b", "com.a", "com.c", "com.d", "com.e"),
      result.appTotalsTodayMs.keys.toList(),
    )
    assertEquals(
      listOf(120L, 60L, 60L, 10L, 5L).map { it * 60_000L },
      result.appTotalsTodayMs.values.toList(),
    )
    assertEquals(256L * 60_000L, result.todayTotalMs) // totals include every app, not just the top 5
  }

  @Test
  fun appTotals_onlyCountToday_notEarlierDays() {
    val sessions = listOf(
      session("com.old", dec(28, 10, 0), dec(28, 12, 0)), // 120m yesterday
      session("com.new", dec(29, 10, 0), dec(29, 10, 30)), // 30m today
    )
    val result = aggregate(sessions)
    assertEquals(mapOf("com.new" to 30L * 60_000L), result.appTotalsTodayMs)
    assertEquals(120L * 60_000L, result.last7Days[5].totalMs)
  }

  // ----- Empty / calendar labels -----

  @Test
  fun noSessions_returnsZeros_withSevenConsecutiveLocalDaysEndingToday() {
    val result = aggregate(emptyList())

    assertEquals(0L, result.todayTotalMs)
    assertEquals(List(24) { 0L }, result.hourlyTodayMs)
    assertTrue(result.appTotalsTodayMs.isEmpty())

    val days = result.last7Days
    assertEquals(7, days.size)
    assertEquals(listOf("Wed", "Thu", "Fri", "Sat", "Sun", "Mon", "Tue"), days.map { it.label })
    assertEquals((20810L..20816L).toList(), days.map { it.epochDay })
    assertEquals(20816L, days.last().epochDay) // 2026-12-29
    assertTrue(days.all { it.totalMs == 0L })
  }

  @Test
  fun calendarHelpers_matchKnownDates() {
    assertEquals(0L, UsageAggregator.epochDayAt(utcAt(1970, 1, 1, 0, 0), utc))
    assertEquals(20816L, UsageAggregator.epochDayAt(utcAt(2026, 12, 29, 0, 0), utc))
    assertEquals(20816L, UsageAggregator.epochDayAt(utcAt(2026, 12, 29, 23, 59), utc))
    assertEquals(dec(29, 0, 0), UsageAggregator.startOfEpochDay(20816L, utc))
    assertEquals(windowStart, UsageAggregator.windowStartMs(now, utc))
    assertEquals(dec(29, 0, 0), UsageAggregator.windowStartMs(now, utc, days = 1))

    assertEquals("Thu", UsageAggregator.weekdayLabel(0L, Locale.US))
    assertEquals("Tue", UsageAggregator.weekdayLabel(20816L, Locale.US))
    assertEquals("Mon", UsageAggregator.weekdayLabel(20815L, Locale.US)) // 2026-12-28
    assertEquals("Sun", UsageAggregator.weekdayLabel(20814L, Locale.US)) // 2026-12-27
  }

  @Test
  fun springForwardDst_keepsRealDurationsAndLocalHourBuckets() {
    val newYork = TimeZone.getTimeZone("America/New_York")
    // 2026-03-08: clocks jump 02:00 EST -> 03:00 EDT. 00:30 EST = 05:30 UTC, 04:00 EDT = 08:00 UTC.
    val start = utcAt(2026, 3, 8, 5, 30)
    val end = utcAt(2026, 3, 8, 8, 0)
    val result = aggregate(
      listOf(session("com.video", start, end)),
      at = end,
      timeZone = newYork,
    )

    assertEquals(150L * 60_000L, result.todayTotalMs) // 2.5 real hours, not 3.5
    assertEquals(30L * 60_000L, result.hourlyTodayMs[0])
    assertEquals(60L * 60_000L, result.hourlyTodayMs[1])
    assertEquals(0L, result.hourlyTodayMs[2]) // 02:00 hour does not exist that day
    assertEquals(60L * 60_000L, result.hourlyTodayMs[3])
  }

  // ----- Permissionless / pure empty snapshot -----

  @Test
  fun permissionlessEmptyInsights_hasZeroDataAndNoDays() {
    val empty = UsageInsights.empty(hasPermission = false)

    assertFalse(empty.hasPermission)
    assertEquals(0L, empty.todayTotalMs)
    assertEquals(24, empty.hourlyTodayMs.size)
    assertTrue(empty.hourlyTodayMs.all { it == 0L })
    assertTrue(empty.last7Days.isEmpty())
    assertTrue(empty.topApps.isEmpty())

    val grantedButEmpty = UsageInsights.empty(hasPermission = true)
    assertTrue(grantedButEmpty.hasPermission)
    assertEquals(empty.copy(hasPermission = true), grantedButEmpty)
  }

  // ----- Formatting -----

  @Test
  fun durationFormatting_coversSecondsMinutesAndHours() {
    assertEquals("0m", formatUsageDuration(0L))
    assertEquals("0m", formatUsageDuration(-5_000L))
    assertEquals("<1m", formatUsageDuration(30_000L))
    assertEquals("<1m", formatUsageDuration(59_999L))
    assertEquals("1m", formatUsageDuration(60_000L))
    assertEquals("42m", formatUsageDuration(42L * 60_000L + 59_000L))
    assertEquals("1h", formatUsageDuration(60L * 60_000L))
    assertEquals("2h 14m", formatUsageDuration(134L * 60_000L))

    assertEquals("0m", formatUsageDurationWithMinutes(0L))
    assertEquals("<1m", formatUsageDurationWithMinutes(30_000L))
    assertEquals("42m", formatUsageDurationWithMinutes(42L * 60_000L))
    assertEquals("1h 0m", formatUsageDurationWithMinutes(60L * 60_000L))
    assertEquals("2h 14m", formatUsageDurationWithMinutes(134L * 60_000L))
  }
}
