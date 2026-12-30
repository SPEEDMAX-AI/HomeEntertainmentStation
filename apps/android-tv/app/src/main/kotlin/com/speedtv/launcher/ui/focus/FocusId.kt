package com.speedtv.launcher.ui.focus

import com.speedtv.launcher.data.WallpaperId
import com.speedtv.launcher.data.WidgetId

enum class SettingsSection(val key: String, val title: String) {
  WALLPAPER("wallpaper", "Wallpaper"),
  WIDGETS("widgets", "Widgets"),
  HEALTH("health", "Health"),
  INTEGRATIONS("integrations", "Integrations"),
}

enum class SettingsActionId(val key: String, val title: String) {
  SYSTEM("system", "TV system settings"),
  NETWORK("network", "Network settings"),
  ACCESSIBILITY("accessibility", "Accessibility settings"),
  USAGE_ACCESS("usage_access", "Usage access settings"),
}

enum class SettingsIntegrationId(val key: String, val title: String, val detail: String) {
  TMDB("tmdb", "TMDB API key", "Trending movies and TV metadata"),
  IPTV("iptv", "IPTV playlist URL", "Live channels playlist"),
  STEAM_DECK("steam_deck", "Steam Deck MAC / HDMI input", "Wake on LAN and input mapping"),
}

sealed interface FocusId {
  data object TabHome : FocusId
  data object TabWatching : FocusId
  data object TabGallery : FocusId
  data object TabIptv : FocusId
  data object TabGaming : FocusId
  data object TabInsights : FocusId
  data object ToolbarSearch : FocusId
  data object ToolbarWidgets : FocusId
  data object ToolbarWallpaper : FocusId
  data object ToolbarWifi : FocusId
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
  data class SettingsTab(val section: SettingsSection) : FocusId
  data class SettingsAction(val id: SettingsActionId) : FocusId
  data class SettingsIntegration(val id: SettingsIntegrationId) : FocusId
  data object PanelClose : FocusId
}

val FocusId.isDockFocus: Boolean get() = this is FocusId.DockApp || this == FocusId.DockLibrary

fun FocusId.testTag(): String = when (this) {
  FocusId.TabHome -> "tab_home"
  FocusId.TabWatching -> "tab_watching"
  FocusId.TabGallery -> "tab_gallery"
  FocusId.TabIptv -> "tab_iptv"
  FocusId.TabGaming -> "tab_gaming"
  FocusId.TabInsights -> "tab_insights"
  FocusId.ToolbarSearch -> "toolbar_search"
  FocusId.ToolbarWidgets -> "toolbar_widgets"
  FocusId.ToolbarWallpaper -> "toolbar_wallpaper"
  FocusId.ToolbarWifi -> "toolbar_wifi"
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
  is FocusId.SettingsTab -> "settings_tab_${section.key}"
  is FocusId.SettingsAction -> "settings_action_${id.key}"
  is FocusId.SettingsIntegration -> "settings_integration_${id.key}"
  FocusId.PanelClose -> "panel_close"
}
