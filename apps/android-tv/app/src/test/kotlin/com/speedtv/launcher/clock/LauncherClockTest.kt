package com.speedtv.launcher.clock

import java.util.Calendar
import java.util.Locale
import java.util.TimeZone
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class LauncherClockTest {
  private val utc: TimeZone = TimeZone.getTimeZone("UTC")

  private fun epoch(
    year: Int,
    month: Int,
    day: Int,
    hour: Int = 0,
    minute: Int = 0,
    second: Int = 0,
    zone: TimeZone = utc,
  ): Long = Calendar.getInstance(zone, Locale.US).apply {
    clear()
    set(year, month, day, hour, minute, second)
  }.timeInMillis

  private fun clock(zone: TimeZone = utc) = SystemLauncherClock(
    locale = Locale.US,
    timeZone = zone,
    timeSource = { 0L },
  )

  @Test
  fun `snapshot formats 24 hour time seconds date and timezone deterministically`() {
    val instant = epoch(2024, Calendar.FEBRUARY, 29, 23, 7, 5)
    val snapshot = clock().snapshot(instant)
    assertEquals("23:07", snapshot.time)
    assertEquals("05", snapshot.seconds)
    assertEquals("Thu, Feb 29", snapshot.shortDate)
    assertEquals("Thursday", snapshot.weekday)
    assertEquals("February 2024", snapshot.monthYear)
    assertEquals(instant, snapshot.epochMillis)

    val plusTwo = TimeZone.getTimeZone("GMT+02:00")
    val shifted = clock(plusTwo).snapshot(instant)
    assertEquals("01:07", shifted.time)
    assertEquals("Friday", shifted.weekday)
    assertEquals("March 2024", shifted.monthYear)
  }

  @Test
  fun `calendar is Monday first and marks exactly one leap day`() {
    val snapshot = clock().snapshot(epoch(2024, Calendar.FEBRUARY, 29))
    val cells = snapshot.calendarCells
    assertEquals(35, cells.size)
    assertEquals(0, cells.size % 7)
    assertEquals(List<CalendarCell?>(3) { null }, cells.take(3).map { it.day })
    assertEquals(1, cells[3].day)
    assertEquals(29, cells.count { it.day != null })
    assertEquals(29, cells.single { it.isToday }.day)
    assertTrue(cells.take(3).none { it.isToday })
  }

  @Test
  fun `sunday starts in the sixth leading cell and non leap February has 28 days`() {
    val january = clock().snapshot(epoch(2023, Calendar.JANUARY, 1))
    assertEquals(6, january.calendarCells.indexOfFirst { it.day == 1 })
    assertTrue(january.calendarCells.single { it.isToday }.day == 1)

    val february = clock().snapshot(epoch(2023, Calendar.FEBRUARY, 15))
    assertEquals(28, february.calendarCells.count { it.day != null })
    assertEquals(15, february.calendarCells.single { it.isToday }.day)
    assertFalse(february.calendarCells.any { it.day == 29 })
  }

  @Test
  fun `december cells are padded to complete weeks`() {
    val snapshot = clock().snapshot(epoch(2026, Calendar.DECEMBER, 29))
    assertEquals(31, snapshot.calendarCells.count { it.day != null })
    assertEquals(0, snapshot.calendarCells.size % 7)
    assertEquals(29, snapshot.calendarCells.single { it.isToday }.day)
    assertTrue(snapshot.calendarCells.takeWhile { it.day == null }.all { !it.isToday })
  }
}
