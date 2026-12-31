package com.speedtv.launcher.runtime.domain.model

import androidx.annotation.DrawableRes

enum class HomeTab { HOME, CONTINUE_WATCHING, GALLERY, IPTV, GAMING, INSIGHTS }

enum class WallpaperId(val storageKey: String) {
  SPECTRUM("spectrum"),
  QUINTET("quintet"),
  QUARTET("quartet"),
  TRIAD("triad"),
  DUO("duo"),
  GRAPHITE("graphite"),
}

enum class WidgetId(
  val storageKey: String,
  val columnSpan: Int,
  val rowSpan: Int = 1,
) {
  WEATHER("widget-weather", 2),
  CALENDAR("widget-calendar", 2),
  SECONDS_CLOCK("widget-clock", 2),
  STOCKS("widget-stocks", 2),
  KANJI("widget-kanji", 2),
  GROK("widget-ai", 2),
  HACKER_NEWS("widget-news", 2),
  MINI_WEATHER("widget-mini-weather", 1),
  MINI_CLOCK("widget-mini-clock", 1),
  MINI_DATE("widget-mini-date", 1),
  MINI_MUSIC("widget-mini-music", 1),
  PHOTO_GALLERY("widget-gallery", 4, rowSpan = 2),
}

data class Wallpaper(
  val id: WallpaperId,
  val name: String,
  @DrawableRes val backgroundRes: Int?,
  @DrawableRes val thumbnailRes: Int?,
)

enum class WidgetContentKind {
  WEATHER, CALENDAR, SECONDS_CLOCK, STOCKS, KANJI, GROK, NEWS,
  MINI_WEATHER, MINI_CLOCK, MINI_DATE, MINI_MUSIC, GALLERY,
}

data class WidgetDefinition(
  val id: WidgetId,
  val name: String,
  val detail: String,
  val kind: WidgetContentKind,
)

data class LauncherApp(
  val id: String,
  val name: String,
  val icon: AppIconModel,
  val brandColorArgb: Long,
  val iconUri: String? = null,
  val packageName: String? = null,
  val activityName: String? = null,
  // True when the Leanback activity/application declares a wide TV banner.
  val hasBanner: Boolean = false,
)

sealed interface AppIconModel {
  data class Resource(@DrawableRes val resId: Int) : AppIconModel
  data class BrandMark(val brand: Brand) : AppIconModel
}

enum class Brand { NETFLIX, YOUTUBE, PRIME, PLEX, DISNEY, SPOTIFY }

data class InputSource(
  val id: String,
  val name: String,
  val source: String,
  val status: String,
  @DrawableRes val artworkRes: Int,
  @DrawableRes val iconRes: Int,
  val iconUri: String? = null,
  val packageName: String? = null,
  val inputType: Int? = null,
  val isPassthrough: Boolean = false,
)

enum class MediaKind { CONTINUE_WATCHING, RECOMMENDATION }
enum class WatchNextType { CONTINUE, NEXT, NEW, WATCHLIST }

data class MediaItem(
  val id: String,
  val title: String,
  val source: String,
  val remaining: String,
  val detail: String,
  @DrawableRes val artworkRes: Int,
  val progress: Float,
  val sourceColorArgb: Long,
  val sourceProviderId: String? = null,
  val sourcePackageName: String? = null,
  val artworkUri: String? = null,
  val previewVideoUri: String? = null,
  val playbackIntentUri: String? = null,
  val kind: MediaKind = MediaKind.CONTINUE_WATCHING,
  val watchNextType: WatchNextType? = null,
  val lastEngagementTimeMs: Long? = null,
  val channelId: Long? = null,
  val programWeight: Int? = null,
  val durationMs: Long? = null,
  val playbackPositionMs: Long? = null,
  val internalProviderId: String? = null,
  /** movie | series | episode | live | video | app | game | unknown (for the Watching API). */
  val contentType: String = "unknown",
  val isLive: Boolean = false,
  /** Provider content id from TvProvider (stable across Watch Next / Preview rows when supplied). */
  val contentId: String? = null,
  /** 16:9 thumbnail art URI when the provider supplies one separately from poster art. */
  val thumbnailUri: String? = null,
)

data class LauncherContent(
  val dockApps: List<LauncherApp>,
  val libraryApps: List<LauncherApp>,
  val inputs: List<InputSource>,
  val continueWatching: List<MediaItem>,
  val wallpapers: List<Wallpaper>,
  val widgets: List<WidgetDefinition>,
  val recommendations: List<MediaItem> = emptyList(),
)

data class LauncherPreferences(
  val wallpaperId: WallpaperId = WallpaperId.SPECTRUM,
  val enabledWidgetIds: List<WidgetId> = emptyList(),
)

sealed interface WidgetData {
  val widgetId: WidgetId
  data class Static(
    override val widgetId: WidgetId,
    val definition: WidgetDefinition,
  ) : WidgetData
}
