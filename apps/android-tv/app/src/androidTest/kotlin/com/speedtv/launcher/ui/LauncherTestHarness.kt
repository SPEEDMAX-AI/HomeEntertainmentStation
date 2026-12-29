package com.speedtv.launcher.ui

import androidx.compose.ui.test.junit4.ComposeContentTestRule
import androidx.compose.ui.test.onAllNodesWithTag
import com.speedtv.launcher.clock.CalendarCell
import com.speedtv.launcher.clock.ClockSnapshot
import com.speedtv.launcher.clock.LauncherClock
import com.speedtv.launcher.data.LauncherPreferences
import com.speedtv.launcher.data.LauncherPreferencesStore
import com.speedtv.launcher.data.WallpaperId
import com.speedtv.launcher.data.WidgetId
import com.speedtv.launcher.ui.theme.SpeedTvTheme
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.flowOf

internal class FakeLauncherPreferencesStore(
  var preferences: LauncherPreferences = LauncherPreferences(),
) : LauncherPreferencesStore {
  val widgetWrites = mutableListOf<List<WidgetId>>()
  val wallpaperWrites = mutableListOf<WallpaperId>()

  override suspend fun read(): LauncherPreferences = preferences

  override suspend fun setWallpaper(id: WallpaperId) {
    wallpaperWrites += id
    preferences = preferences.copy(wallpaperId = id)
  }

  override suspend fun setEnabledWidgets(ids: List<WidgetId>) {
    widgetWrites += ids
    preferences = preferences.copy(enabledWidgetIds = ids)
  }
}

internal object FixedLauncherClock : LauncherClock {
  override val ticks: Flow<Long> = flowOf(0L)
  override fun snapshot(epochMillis: Long): ClockSnapshot = ClockSnapshot(
    epochMillis = epochMillis,
    time = "21:45",
    seconds = "09",
    shortDate = "Tue, Dec 29",
    weekday = "Tuesday",
    monthYear = "December 2026",
    calendarCells = buildList {
      repeat(1) { add(CalendarCell(null, false)) }
      for (day in 1..31) add(CalendarCell(day, day == 29))
      repeat(3) { add(CalendarCell(null, false)) }
    },
  )
}

internal fun ComposeContentTestRule.launchLauncher(
  preferences: LauncherPreferences = LauncherPreferences(),
): Pair<LauncherViewModel, FakeLauncherPreferencesStore> {
  val store = FakeLauncherPreferencesStore(preferences)
  val viewModel = LauncherViewModel(store, FixedLauncherClock)
  setContent {
    SpeedTvTheme { LauncherScreen(viewModel) }
  }
  waitForTag("input_hdmi1")
  return viewModel to store
}

internal fun ComposeContentTestRule.waitForTag(tag: String, timeoutMillis: Long = 5000) {
  waitUntil(timeoutMillis) {
    onAllNodesWithTag(tag).fetchSemanticsNodes().isNotEmpty()
  }
  waitForIdle()
}

internal fun ComposeContentTestRule.waitForTagToDisappear(tag: String, timeoutMillis: Long = 5000) {
  waitUntil(timeoutMillis) {
    onAllNodesWithTag(tag).fetchSemanticsNodes().isEmpty()
  }
  waitForIdle()
}
