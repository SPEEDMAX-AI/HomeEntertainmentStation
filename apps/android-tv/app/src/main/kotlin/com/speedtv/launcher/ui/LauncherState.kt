package com.speedtv.launcher.ui

import com.speedtv.launcher.clock.ClockSnapshot
import com.speedtv.launcher.data.HomeTab
import com.speedtv.launcher.data.LauncherCatalog
import com.speedtv.launcher.data.LauncherContent
import com.speedtv.launcher.data.WallpaperId
import com.speedtv.launcher.data.WidgetId
import com.speedtv.launcher.runtime.domain.ProviderError
import com.speedtv.launcher.runtime.domain.WidgetLayoutCapabilities
import com.speedtv.launcher.runtime.domain.providers.NowPlaying
import com.speedtv.launcher.ui.focus.FocusId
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
  val focusedId: FocusId = FocusId.Input("hdmi1"),
  val lastHomeContentFocus: FocusId = FocusId.Input("hdmi1"),
  val lastWatchingContentFocus: FocusId = FocusId.Media("dune"),
  val overlay: LauncherOverlay = LauncherOverlay.None,
  val overlayClosing: Boolean = false,
)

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
}

val LauncherUiState.dockExpanded: Boolean
  get() = overlay == LauncherOverlay.None && !overlayClosing && focusedId.isDockFocus
