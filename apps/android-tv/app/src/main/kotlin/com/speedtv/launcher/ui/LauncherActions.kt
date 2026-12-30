package com.speedtv.launcher.ui

import com.speedtv.launcher.data.HomeTab
import com.speedtv.launcher.data.WallpaperId
import com.speedtv.launcher.data.WidgetId
import com.speedtv.launcher.ui.focus.FocusId
import com.speedtv.launcher.ui.focus.SettingsIntegrationId
import com.speedtv.launcher.ui.focus.SettingsSection

enum class WidgetMoveTrigger { DPAD_RIGHT, LONG_CENTER }

enum class SystemSettingsTarget { SYSTEM, NETWORK, ACCESSIBILITY, USAGE_ACCESS }

sealed interface LauncherAction {
  data class FocusChanged(val id: FocusId) : LauncherAction
  data class NavigateToolbar(val delta: Int) : LauncherAction
  data object FocusPanelClose : LauncherAction
  data class RequestPanelFocus(val id: FocusId) : LauncherAction
  data class SelectTab(val tab: HomeTab, val moveToContent: Boolean) : LauncherAction
  data object OpenAppLibrary : LauncherAction
  data object OpenWallpaperPanel : LauncherAction
  data object OpenWidgetPanel : LauncherAction
  data class OpenSettingsPanel(
    val section: SettingsSection = SettingsSection.HEALTH,
    val returnFocus: FocusId = FocusId.ToolbarSettings,
  ) : LauncherAction
  data class SelectSettingsSection(val section: SettingsSection) : LauncherAction
  data class OpenSystemSettings(val target: SystemSettingsTarget) : LauncherAction
  data class OpenIntegration(val id: SettingsIntegrationId) : LauncherAction
  data object OpenSystemSettingsUnavailable : LauncherAction
  data object CloseOverlay : LauncherAction
  data class OverlayExitFinished(val returnFocus: FocusId) : LauncherAction
  data class ChooseWallpaper(val id: WallpaperId) : LauncherAction
  data class ToggleWidget(val id: WidgetId) : LauncherAction
  data class BeginWidgetMove(val id: WidgetId, val trigger: WidgetMoveTrigger) : LauncherAction
  data class MoveWidget(val delta: Int) : LauncherAction
  data object DropWidget : LauncherAction
  data object CancelWidgetMove : LauncherAction
  data object RetryWidgetLayoutSave : LauncherAction
  data class ActivateApp(val id: String) : LauncherAction
  data class ActivateInput(val id: String) : LauncherAction
  data class ActivateMedia(val id: String) : LauncherAction
  data class ActivateWidget(val id: WidgetId) : LauncherAction
  data object EnterGalleryImmersive : LauncherAction
  data object ExitGalleryImmersive : LauncherAction
  data object OpenSearch : LauncherAction
  data object OpenSettings : LauncherAction
  data object EnterIptvFullscreen : LauncherAction
  data object ExitIptvFullscreen : LauncherAction
  data class UpdateNetworkStatus(val connected: Boolean) : LauncherAction
  data class UpdateWifiStatus(val connected: Boolean, val level: Int, val rssiDbm: Int?) : LauncherAction
  data object SearchUnavailable : LauncherAction
  data object SettingsUnavailable : LauncherAction
}
