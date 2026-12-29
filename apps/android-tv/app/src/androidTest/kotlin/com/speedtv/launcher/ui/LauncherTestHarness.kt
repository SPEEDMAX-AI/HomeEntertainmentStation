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
import com.speedtv.launcher.runtime.data.AggregatingLauncherRepository
import com.speedtv.launcher.runtime.data.DefaultProviderRegistry
import com.speedtv.launcher.runtime.data.local.LocalMockAppCatalog
import com.speedtv.launcher.runtime.data.local.LocalMockAppLauncher
import com.speedtv.launcher.runtime.data.local.LocalMockContentProvider
import com.speedtv.launcher.runtime.data.local.LocalMockInputProvider
import com.speedtv.launcher.runtime.data.local.LocalMockMediaLauncher
import com.speedtv.launcher.runtime.data.local.LocalMockWidgetLayoutProvider
import com.speedtv.launcher.runtime.domain.RuntimeFeatureFlags
import com.speedtv.launcher.runtime.domain.SourceMode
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

internal data class LayoutLauncherHarness(
  val viewModel: LauncherViewModel,
  val preferencesStore: FakeLauncherPreferencesStore,
  val layoutProvider: LocalMockWidgetLayoutProvider,
)

internal fun ComposeContentTestRule.launchLauncherWithLayout(
  initialOrder: List<WidgetId>,
  canReorder: Boolean = true,
  preferences: LauncherPreferences = LauncherPreferences(),
): LayoutLauncherHarness {
  val store = FakeLauncherPreferencesStore(preferences)
  val layoutProvider = LocalMockWidgetLayoutProvider(
    initialOrderedIds = initialOrder,
    canReorder = canReorder,
    timeSource = { 0L },
  )
  val registry = DefaultProviderRegistry(
    LocalMockContentProvider(timeSource = { 0L }),
    LocalMockInputProvider(timeSource = { 0L }),
    LocalMockAppCatalog(timeSource = { 0L }),
  )
  val repository = AggregatingLauncherRepository(
    registry = registry,
    layoutProvider = layoutProvider,
    flags = RuntimeFeatureFlags(sourceMode = SourceMode.MOCK_ONLY),
    appLauncher = LocalMockAppLauncher(),
    mediaLauncher = LocalMockMediaLauncher(),
    timeSource = { 0L },
  )
  val viewModel = LauncherViewModel(store, FixedLauncherClock, repository = repository)
  setContent {
    SpeedTvTheme { LauncherScreen(viewModel) }
  }
  waitForTag("input_hdmi1")
  return LayoutLauncherHarness(viewModel, store, layoutProvider)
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
