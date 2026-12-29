package com.speedtv.launcher.ui.focus

import com.speedtv.launcher.data.WallpaperId
import com.speedtv.launcher.data.WidgetId

sealed interface FocusId {
  data object TabHome : FocusId
  data object TabWatching : FocusId
  data object ToolbarSearch : FocusId
  data object ToolbarWidgets : FocusId
  data object ToolbarWallpaper : FocusId
  data object ToolbarSettings : FocusId
  data class Input(val id: String) : FocusId
  data class Media(val id: String) : FocusId
  data class HomeWidget(val id: WidgetId) : FocusId
  data class DockApp(val id: String) : FocusId
  data object DockLibrary : FocusId
  data class LibraryApp(val id: String) : FocusId
  data object LibraryClose : FocusId
  data class WallpaperChoice(val id: WallpaperId) : FocusId
  data class WidgetChoice(val id: WidgetId) : FocusId
  data object PanelClose : FocusId
}

val FocusId.isDockFocus: Boolean get() = this is FocusId.DockApp || this == FocusId.DockLibrary

fun FocusId.testTag(): String = when (this) {
  FocusId.TabHome -> "tab_home"
  FocusId.TabWatching -> "tab_watching"
  FocusId.ToolbarSearch -> "toolbar_search"
  FocusId.ToolbarWidgets -> "toolbar_widgets"
  FocusId.ToolbarWallpaper -> "toolbar_wallpaper"
  FocusId.ToolbarSettings -> "toolbar_settings"
  is FocusId.Input -> "input_$id"
  is FocusId.Media -> "media_$id"
  is FocusId.HomeWidget -> when (id) {
    WidgetId.WEATHER -> "widget_weather"
    WidgetId.PHOTO_GALLERY -> "widget_gallery"
    else -> "widget_${id.storageKey.removePrefix("widget-").replace('-', '_')}"
  }
  is FocusId.DockApp -> "dock_$id"
  FocusId.DockLibrary -> "dock_library"
  is FocusId.LibraryApp -> "library_$id"
  FocusId.LibraryClose -> "library_close"
  is FocusId.WallpaperChoice -> "wallpaper_${id.storageKey}"
  is FocusId.WidgetChoice -> "widget_choice_${id.storageKey.removePrefix("widget-").replace('-', '_')}"
  FocusId.PanelClose -> "panel_close"
}
