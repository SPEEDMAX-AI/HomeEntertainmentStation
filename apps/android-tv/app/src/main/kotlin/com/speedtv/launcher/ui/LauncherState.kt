package com.speedtv.launcher.ui

import com.speedtv.launcher.clock.ClockSnapshot
import com.speedtv.launcher.data.HomeTab
import com.speedtv.launcher.data.LauncherCatalog
import com.speedtv.launcher.data.LauncherContent
import com.speedtv.launcher.data.WallpaperId
import com.speedtv.launcher.data.WidgetId
import com.speedtv.launcher.runtime.domain.ProviderError
import com.speedtv.launcher.runtime.domain.WidgetLayoutCapabilities
import com.speedtv.launcher.runtime.domain.model.MediaItem
import com.speedtv.launcher.runtime.domain.providers.NowPlaying
import com.speedtv.launcher.ui.focus.FocusId
import com.speedtv.launcher.ui.focus.SettingsSection
import com.speedtv.launcher.ui.focus.isDockFocus

data class LauncherUiState(
  val isReady: Boolean = false,
  val content: LauncherContent = LauncherCatalog.content,
  val staleContentSections: Set<LauncherContentSection> = emptySet(),
  val selectedTab: HomeTab = HomeTab.HOME,
  val wallpaperId: WallpaperId = WallpaperId.SPECTRUM,
  val enabledWidgetIds: List<WidgetId> = emptyList(),
  val persistedWidgetIds: List<WidgetId> = emptyList(),
  val widgetLayoutRevision: Long = 0L,
  val widgetLayoutCapabilities: WidgetLayoutCapabilities = WidgetLayoutCapabilities(canReorder = false),
  val widgetMove: WidgetMoveSession? = null,
  val widgetLayoutSave: WidgetLayoutSaveUi = WidgetLayoutSaveUi(LayoutSaveStatus.IDLE),
  val clock: ClockSnapshot? = null,
  val nowPlaying: NowPlaying? = null,
  val networkConnected: Boolean = true,
  // True once a real repository snapshot delivered Watching data (not the mock catalog).
  val watchingDataReady: Boolean = false,
  // Real Watching data for the local API; null until a repository snapshot provides it
  // (never falls back to the mock catalog shown in previews/tests).
  val watchingContinueWatching: List<MediaItem>? = null,
  val watchingRecommendations: List<MediaItem>? = null,
  // Real Wi-Fi hardware status for the toolbar signal icon (level 0..4 bars).
  val wifiConnected: Boolean = false,
  val wifiSignalLevel: Int = 0,
  val wifiRssiDbm: Int? = null,
  // Gallery opens full-screen immersive; Back restores the normal header layout.
  val galleryImmersive: Boolean = false,
  // IPTV fullscreen hides the launcher toolbar/edges; Back or the on-screen button exits.
  val iptvFullscreen: Boolean = false,
  // Horizontal rows page in increments of MEDIA_PAGE_SIZE as focus approaches
  // the end of the loaded items; the ViewModel grows the limit on demand.
  val watchNextLimit: Int = MEDIA_PAGE_SIZE,
  val recommendationLimit: Int = MEDIA_PAGE_SIZE,
  val focusedId: FocusId = FocusId.TabHome,
  val lastHomeContentFocus: FocusId = FocusId.TabHome,
  val lastWatchingContentFocus: FocusId = FocusId.Media("dune"),
  val overlay: LauncherOverlay = LauncherOverlay.None,
  val overlayClosing: Boolean = false,
)

const val MEDIA_PAGE_SIZE = 8

enum class LauncherContentSection { APPS, INPUTS, CONTINUE_WATCHING, RECOMMENDED }

data class WidgetMoveSession(
  val draggedId: WidgetId,
  val originalOrder: List<WidgetId>,
  val originalFocus: FocusId.WidgetChoice,
  val pickupGeneration: Long,
)

enum class LayoutSaveStatus { IDLE, SAVING, SAVED, ERROR }

data class WidgetLayoutSaveUi(
  val status: LayoutSaveStatus,
  val generation: Long = 0L,
  val error: ProviderError? = null,
)

sealed interface LauncherOverlay {
  data object None : LauncherOverlay
  data object AppLibrary : LauncherOverlay
  data class WallpaperPanel(val returnFocus: FocusId) : LauncherOverlay
  data class WidgetPanel(val returnFocus: FocusId) : LauncherOverlay
  data class SettingsPanel(val section: SettingsSection, val returnFocus: FocusId) : LauncherOverlay
}

val LauncherUiState.dockExpanded: Boolean
  get() = overlay == LauncherOverlay.None && !overlayClosing && focusedId.isDockFocus

/** The legacy Widgets panel and the Widgets section of the Settings hub share move/reorder. */
val LauncherOverlay.isWidgetWorkspace: Boolean
  get() = this is LauncherOverlay.WidgetPanel ||
    (this is LauncherOverlay.SettingsPanel && section == SettingsSection.WIDGETS)

val LauncherUiState.isWidgetWorkspace: Boolean get() = overlay.isWidgetWorkspace

val LauncherOverlay.isPanelOverlay: Boolean
  get() = this is LauncherOverlay.WallpaperPanel ||
    this is LauncherOverlay.WidgetPanel ||
    this is LauncherOverlay.SettingsPanel
