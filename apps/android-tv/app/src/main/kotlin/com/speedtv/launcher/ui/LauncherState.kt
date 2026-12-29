package com.speedtv.launcher.ui

import com.speedtv.launcher.clock.ClockSnapshot
import com.speedtv.launcher.data.HomeTab
import com.speedtv.launcher.data.LauncherCatalog
import com.speedtv.launcher.data.LauncherContent
import com.speedtv.launcher.data.WallpaperId
import com.speedtv.launcher.data.WidgetId
import com.speedtv.launcher.ui.focus.FocusId
import com.speedtv.launcher.ui.focus.isDockFocus

data class LauncherUiState(
  val isReady: Boolean = false,
  val content: LauncherContent = LauncherCatalog.content,
  val selectedTab: HomeTab = HomeTab.HOME,
  val wallpaperId: WallpaperId = WallpaperId.SPECTRUM,
  val enabledWidgetIds: List<WidgetId> = emptyList(),
  val clock: ClockSnapshot? = null,
  val focusedId: FocusId = FocusId.Input("hdmi1"),
  val lastHomeContentFocus: FocusId = FocusId.Input("hdmi1"),
  val lastWatchingContentFocus: FocusId = FocusId.Media("dune"),
  val overlay: LauncherOverlay = LauncherOverlay.None,
  val overlayClosing: Boolean = false,
)

sealed interface LauncherOverlay {
  data object None : LauncherOverlay
  data object AppLibrary : LauncherOverlay
  data class WallpaperPanel(val returnFocus: FocusId) : LauncherOverlay
  data class WidgetPanel(val returnFocus: FocusId) : LauncherOverlay
}

val LauncherUiState.dockExpanded: Boolean
  get() = overlay == LauncherOverlay.None && !overlayClosing && focusedId.isDockFocus
