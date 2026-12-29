package com.speedtv.launcher.clock

import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.isActive
import java.text.SimpleDateFormat
import java.util.Calendar
import java.util.Locale
import java.util.TimeZone

data class CalendarCell(val day: Int?, val isToday: Boolean)

data class ClockSnapshot(
  val epochMillis: Long,
  val time: String,
  val seconds: String,
  val shortDate: String,
  val weekday: String,
  val monthYear: String,
  val calendarCells: List<CalendarCell>,
)

interface LauncherClock {
  val ticks: Flow<Long>
  fun snapshot(epochMillis: Long): ClockSnapshot
}

class SystemLauncherClock(
  private val locale: Locale = Locale.getDefault(),
  private val timeZone: TimeZone = TimeZone.getDefault(),
  private val timeSource: () -> Long = System::currentTimeMillis,
) : LauncherClock {
  override val ticks: Flow<Long> = flow {
    while (currentCoroutineContext().isActive) {
      val now = timeSource()
      emit(now)
      delay((1000L - now.mod(1000L)).coerceAtLeast(1L))
    }
  }

  override fun snapshot(epochMillis: Long): ClockSnapshot {
    val now = Calendar.getInstance(timeZone, locale).apply { timeInMillis = epochMillis }
    val month = Calendar.getInstance(timeZone, locale).apply {
      timeInMillis = epochMillis
      set(Calendar.DAY_OF_MONTH, 1)
    }
    val leading = (month.get(Calendar.DAY_OF_WEEK) + 5) % 7
    val days = month.getActualMaximum(Calendar.DAY_OF_MONTH)
    val cells = buildList {
      repeat(leading) { add(CalendarCell(day = null, isToday = false)) }
      for (day in 1..days) {
        add(CalendarCell(day = day, isToday = day == now.get(Calendar.DAY_OF_MONTH)))
      }
      while (size % 7 != 0) add(CalendarCell(day = null, isToday = false))
    }
    return ClockSnapshot(
      epochMillis = epochMillis,
      time = format("HH:mm", epochMillis),
      seconds = format("ss", epochMillis),
      shortDate = format("EEE, MMM d", epochMillis),
      weekday = format("EEEE", epochMillis),
      monthYear = format("MMMM yyyy", epochMillis),
      calendarCells = cells,
    )
  }

  private fun format(pattern: String, epochMillis: Long): String =
    SimpleDateFormat(pattern, locale).apply { this.timeZone = this@SystemLauncherClock.timeZone }.format(epochMillis)
}
