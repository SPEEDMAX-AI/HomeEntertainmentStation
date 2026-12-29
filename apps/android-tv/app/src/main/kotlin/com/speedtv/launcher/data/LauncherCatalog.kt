package com.speedtv.launcher.data

import com.speedtv.launcher.R
import com.speedtv.launcher.runtime.domain.model.AppIconModel
import com.speedtv.launcher.runtime.domain.model.Brand

/** The complete offline catalog. Persistence stores only stable enum/string IDs. */
object LauncherCatalog {
  private val netflix = LauncherApp("netflix", "Netflix", AppIconModel.BrandMark(Brand.NETFLIX), 0xFFE50914L)
  private val youtube = LauncherApp("youtube", "YouTube", AppIconModel.BrandMark(Brand.YOUTUBE), 0xFFFF0033L)
  private val prime = LauncherApp("prime", "Prime Video", AppIconModel.BrandMark(Brand.PRIME), 0xFF00A8E1L)
  private val plex = LauncherApp("plex", "Plex", AppIconModel.BrandMark(Brand.PLEX), 0xFFE5A00DL)
  private val disney = LauncherApp("disney", "Disney+", AppIconModel.BrandMark(Brand.DISNEY), 0xFF72A5FFL)
  private val spotify = LauncherApp("spotify", "Spotify", AppIconModel.BrandMark(Brand.SPOTIFY), 0xFF1ED760L)

  val dockApps: List<LauncherApp> = listOf(netflix, youtube, prime, plex, disney, spotify)

  private fun generic(id: String, name: String, color: Long, icon: Int = R.drawable.ic_app_generic) =
    LauncherApp(id, name, AppIconModel.Resource(icon), color)

  val libraryApps: List<LauncherApp> = listOf(
    netflix, youtube, prime, plex, disney, spotify,
    generic("apple-tv", "Apple TV", 0xFFE8E8E8L, R.drawable.ic_tv),
    generic("vlc", "VLC", 0xFFFF8A38L),
    generic("jellyfin", "Jellyfin", 0xFF9C8CFFL),
    generic("steam-link", "Steam Link", 0xFF66C0F4L, R.drawable.ic_gamepad),
    generic("moonlight", "Moonlight", 0xFFD9FF6CL),
    generic("browser", "Browser", 0xFF73A7FFL),
    generic("app-manager", "App manager", 0xFFA1A9ADL),
    generic("preferences", "Preferences", 0xFFA1A9ADL, R.drawable.ic_settings),
    generic("play-store", "Play Store", 0xFF75C99BL),
    generic("youtube-music", "YouTube Music", 0xFFFF615CL),
    generic("inputs", "TV inputs", 0xFF9AA8FFL, R.drawable.ic_tv),
    generic("downloads", "Downloads", 0xFF82B5DCL),
    generic("help", "Help & feedback", 0xFFA1A9ADL),
  )

  val appLibrary: LauncherApp = generic("app-library", "App library", 0xFFC8102EL, R.drawable.ic_app_library)

  val inputs = listOf(
    InputSource("hdmi1", "HDMI 1", "PlayStation 5", "Playing", R.drawable.artwork_hdmi_game, R.drawable.ic_gamepad),
    InputSource("hdmi2", "HDMI 2", "Live TV", "Live", R.drawable.artwork_hdmi_live, R.drawable.ic_tv),
  )

  val continueWatching = listOf(
    MediaItem("dune", "Dune: Part Two", "Max", "2h 1m left", "2024 · Sci-Fi", R.drawable.artwork_dune, .32f, 0xFFE5A00DL),
    MediaItem("last-of-us", "The Last of Us", "Max", "S1 E6 · 18m left", "Kin", R.drawable.artwork_last_of_us, .68f, 0xFF9DB7A0L),
    MediaItem("batman", "The Batman", "Max", "1h 12m left", "2022 · Crime", R.drawable.artwork_batman, .61f, 0xFFE47442L),
    MediaItem("interstellar", "Interstellar", "Prime Video", "48m left", "2014 · Sci-Fi", R.drawable.artwork_interstellar, .74f, 0xFFC5D9E8L),
  ).map { it.copy(progress = it.progress.coerceIn(0f, 1f)) }

  val wallpapers = listOf(
    Wallpaper(WallpaperId.SPECTRUM, "Spectrum · 6 images", R.drawable.wallpaper_spectrum, R.drawable.wallpaper_spectrum_thumb),
    Wallpaper(WallpaperId.QUINTET, "Quintet · 5 images", R.drawable.wallpaper_quintet, R.drawable.wallpaper_quintet_thumb),
    Wallpaper(WallpaperId.QUARTET, "Quartet · 4 images", R.drawable.wallpaper_quartet, R.drawable.wallpaper_quartet_thumb),
    Wallpaper(WallpaperId.TRIAD, "Triad · 3 images", R.drawable.wallpaper_triad, R.drawable.wallpaper_triad_thumb),
    Wallpaper(WallpaperId.DUO, "Duo · 2 images", R.drawable.wallpaper_duo, R.drawable.wallpaper_duo_thumb),
    Wallpaper(WallpaperId.GRAPHITE, "Blank · Wallpaper off", null, null),
  )

  val widgets = listOf(
    WidgetDefinition(WidgetId.WEATHER, "Weather", "London · 22° · Partly cloudy", WidgetContentKind.WEATHER),
    WidgetDefinition(WidgetId.CALENDAR, "Date & calendar", "Today, weekday and month", WidgetContentKind.CALENDAR),
    WidgetDefinition(WidgetId.SECONDS_CLOCK, "Seconds clock", "Live digital seconds", WidgetContentKind.SECONDS_CLOCK),
    WidgetDefinition(WidgetId.STOCKS, "Stock market", "S&P 500 · NASDAQ · NIKKEI", WidgetContentKind.STOCKS),
    WidgetDefinition(WidgetId.KANJI, "汉字 Kanji", "Character, pinyin and meaning", WidgetContentKind.KANJI),
    WidgetDefinition(WidgetId.GROK, "Grok AI", "Ask anything prompt", WidgetContentKind.GROK),
    WidgetDefinition(WidgetId.HACKER_NEWS, "Hacker News", "Top technology stories", WidgetContentKind.NEWS),
    WidgetDefinition(WidgetId.MINI_WEATHER, "Mini weather", "Small square weather card", WidgetContentKind.MINI_WEATHER),
    WidgetDefinition(WidgetId.MINI_CLOCK, "Mini clock", "Small square digital clock", WidgetContentKind.MINI_CLOCK),
    WidgetDefinition(WidgetId.MINI_DATE, "Mini date", "Small square day and date", WidgetContentKind.MINI_DATE),
    WidgetDefinition(WidgetId.MINI_MUSIC, "Mini now playing", "Small square music card", WidgetContentKind.MINI_MUSIC),
    WidgetDefinition(WidgetId.PHOTO_GALLERY, "Photo gallery", "Photo collage · 2 columns × 2 rows", WidgetContentKind.GALLERY),
  )

  val content = LauncherContent(dockApps, libraryApps, inputs, continueWatching, wallpapers, widgets)

  fun libraryApp(id: String): LauncherApp? = libraryApps.firstOrNull { it.id == id }
  fun widget(id: WidgetId): WidgetDefinition = widgets.first { it.id == id }
}
