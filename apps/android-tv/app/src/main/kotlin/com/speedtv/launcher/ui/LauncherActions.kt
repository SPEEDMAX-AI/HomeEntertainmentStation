package com.speedtv.launcher.ui

import com.speedtv.launcher.data.HomeTab
import com.speedtv.launcher.data.WallpaperId
import com.speedtv.launcher.data.WidgetId
import com.speedtv.launcher.ui.focus.FocusId

sealed interface LauncherAction {
  data class FocusChanged(val id: FocusId) : LauncherAction
  data class NavigateToolbar(val delta: Int) : LauncherAction
  data class SelectTab(val tab: HomeTab, val moveToContent: Boolean) : LauncherAction
  data object OpenAppLibrary : LauncherAction
  data object OpenWallpaperPanel : LauncherAction
  data object OpenWidgetPanel : LauncherAction
  data object CloseOverlay : LauncherAction
  data class OverlayExitFinished(val returnFocus: FocusId) : LauncherAction
  data class ChooseWallpaper(val id: WallpaperId) : LauncherAction
  data class ToggleWidget(val id: WidgetId) : LauncherAction
  data class ActivateApp(val id: String) : LauncherAction
  data class ActivateInput(val id: String) : LauncherAction
  data class ActivateMedia(val id: String) : LauncherAction
  data class ActivateWidget(val id: WidgetId) : LauncherAction
  data object SearchUnavailable : LauncherAction
  data object SettingsUnavailable : LauncherAction
}
