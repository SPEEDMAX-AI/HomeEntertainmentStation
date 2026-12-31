package com.speedtv.launcher.ui.tabs

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.focusable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.speedtv.launcher.data.InputSource
import com.speedtv.launcher.runtime.data.gallery.GalleryPhoto
import com.speedtv.launcher.runtime.data.gallery.GalleryStore
import com.speedtv.launcher.runtime.data.gallery.GalleryUploadServer
import com.speedtv.launcher.runtime.data.gaming.SteamDeckWaker
import com.speedtv.launcher.runtime.data.gaming.SteamDeckWaker.WakeResult
import com.speedtv.launcher.runtime.data.gaming.SteamDeckWaker.WakeResult.Failure
import com.speedtv.launcher.runtime.data.gaming.SteamDeckWaker.WakeResult.Success
import com.speedtv.launcher.runtime.data.iptv.IptvChannel
import com.speedtv.launcher.runtime.data.iptv.IptvConfig
import com.speedtv.launcher.runtime.data.iptv.IptvLocalStore
import com.speedtv.launcher.runtime.data.trending.HttpUrlConnectionTransport
import com.speedtv.launcher.runtime.data.trending.MediaType
import com.speedtv.launcher.runtime.data.trending.TmdbClient
import com.speedtv.launcher.runtime.data.trending.TmdbSettings
import com.speedtv.launcher.runtime.data.trending.TrendingDetailsLoader
import com.speedtv.launcher.runtime.data.trending.TrendingDetailsResult
import com.speedtv.launcher.runtime.data.trending.TrendingRegion
import com.speedtv.launcher.runtime.data.trending.TrendingResult
import com.speedtv.launcher.runtime.data.weather.WeatherClient
import com.speedtv.launcher.runtime.data.weather.WeatherResult
import com.speedtv.launcher.ui.gallery.GalleryGridScreen
import com.speedtv.launcher.ui.gallery.GallerySlideshow
import com.speedtv.launcher.ui.gaming.GamingScreen
import com.speedtv.launcher.ui.gaming.GamingUiState
import com.speedtv.launcher.ui.components.dottedFocusBorder
import com.speedtv.launcher.ui.insights.InsightsUsageContent
import com.speedtv.launcher.ui.insights.TrendingDetailPage
import com.speedtv.launcher.ui.insights.TrendingSection
import com.speedtv.launcher.ui.insights.WeatherSection
import com.speedtv.launcher.ui.insights.rememberUsageInsights
import com.speedtv.launcher.ui.iptv.IptvLoadState
import com.speedtv.launcher.ui.iptv.IptvPlayerScreen
import com.speedtv.launcher.ui.iptv.rememberIptvChannels
import com.speedtv.launcher.ui.theme.LauncherTextStyles
import com.speedtv.launcher.ui.theme.LocalLauncherDimens
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/** Gallery tab: owns the local photo store and LAN upload server while visible. */
@Composable
fun GalleryTab(
  immersive: Boolean = false,
  onEnterImmersive: () -> Unit = {},
  onExitImmersive: () -> Unit = {},
  modifier: Modifier = Modifier,
) {
  val context = LocalContext.current.applicationContext
  val store = remember { GalleryStore(context) }
  val server = remember { GalleryUploadServer(store) }
  val scope = rememberCoroutineScope()
  var photos by remember { mutableStateOf<List<GalleryPhoto>>(emptyList()) }
  var uploadUrl by remember { mutableStateOf<String?>(null) }
  var running by remember { mutableStateOf(false) }
  var uploadUrls by remember { mutableStateOf<List<String>>(emptyList()) }
  var slide by remember { mutableStateOf<GalleryPhoto?>(null) }
  val slideFocus = remember { FocusRequester() }

  // Back first closes a full-screen single photo, otherwise it leaves the
  // immersive Gallery grid and restores the normal header layout.
  BackHandler(enabled = slide != null || immersive) {
    if (slide != null) slide = null else onExitImmersive()
  }

  suspend fun refresh() {
    photos = store.listPhotos()
    uploadUrl = server.uploadUrl()
    uploadUrls = server.uploadUrls()
    running = server.isRunning
  }

  // Phone upload is opt-in: the server (and QR code) stays off until the
  // upload icon is pressed.
  LaunchedEffect(Unit) {
    refresh()
  }
  DisposableEffect(Unit) {
    onDispose { server.stop() }
  }
  LaunchedEffect(running) {
    while (running) {
      delay(2_000)
      refresh()
    }
  }

  if (slide != null) {
    val photo = slide!!
    LaunchedEffect(photo.id) { runCatching { slideFocus.requestFocus() } }
    Box(
      modifier
        .fillMaxSize()
        .background(Color.Black)
        .focusRequester(slideFocus)
        .focusable()
        .onPreviewKeyEvent { event ->
          if (event.type != KeyEventType.KeyDown) return@onPreviewKeyEvent false
          val list = photos
          val index = list.indexOfFirst { it.id == photo.id }
          when (event.key) {
            androidx.compose.ui.input.key.Key.DirectionLeft -> {
              if (index > 0) slide = list[index - 1]
              true
            }
            androidx.compose.ui.input.key.Key.DirectionRight -> {
              if (index in 0 until list.lastIndex) slide = list[index + 1]
              true
            }
            else -> false
          }
        },
    ) {
      GallerySlideshow(photo, Modifier.fillMaxSize())
    }
    return
  }

  GalleryGridScreen(
    photos = photos,
    uploadUrl = uploadUrl,
    onOpenPhoto = { slide = it },
    onStartUpload = {
      scope.launch {
        withContext(Dispatchers.IO) { server.start() }
        refresh()
      }
    },
    onStopUpload = {
      scope.launch {
        withContext(Dispatchers.IO) { server.stop() }
        refresh()
      }
    },
    modifier = modifier,
    isUploadRunning = running,
    uploadUrls = uploadUrls,
    immersive = immersive,
    onEnterImmersive = onEnterImmersive,
  )
}

/** IPTV tab: playlist + EPG load on entry, first channel starts automatically, player is released on exit. */
@Composable
fun IptvTab(
  onOpenSettings: () -> Unit,
  modifier: Modifier = Modifier,
  fullscreen: Boolean = false,
  onToggleFullscreen: (() -> Unit)? = null,
) {
  val context = LocalContext.current.applicationContext
  val config = remember { IptvConfig.read(context) }
  val store = remember { IptvLocalStore(context) }
  val urls = config.effectivePlaylistUrls
  val url = urls.takeIf { it.isNotEmpty() }?.joinToString("\n")
  var refreshNonce by remember { mutableStateOf(0) }
  val loadState = rememberIptvChannels(url, config.epgUrl, refreshNonce)
  val success = loadState as? IptvLoadState.Success
  val channels = success?.channels.orEmpty()
  val epg = success?.epg
  var selected by remember { mutableStateOf<IptvChannel?>(null) }
  var favourites by remember { mutableStateOf(store.loadFavourites()) }
  var recents by remember { mutableStateOf(store.loadRecents()) }
  LaunchedEffect(loadState) {
    android.util.Log.i(
      "SpeedTV",
      "iptv loadState=${loadState::class.simpleName} channels=${channels.size} epg=${epg?.totalProgrammes ?: 0}",
    )
  }
  LaunchedEffect(channels) {
    if (channels.isEmpty()) return@LaunchedEffect
    val current = selected
    if (current == null || channels.none { it.id == current.id }) {
      // Skip provider announcement/login-guide clips (served from /assets/) so opening the
      // IPTV tab starts a real live channel instead of an intro video.
      selected = channels.firstOrNull { ch ->
        !ch.streamUrl.contains("/assets/", ignoreCase = true) &&
          !ch.tvgId.orEmpty().contains("announcement", ignoreCase = true) &&
          !ch.tvgId.orEmpty().contains("guide", ignoreCase = true)
      } ?: channels.firstOrNull()
      android.util.Log.i("SpeedTV", "iptv selected=${selected?.name} url=${selected?.streamUrl}")
    }
  }
  IptvPlayerScreen(
    channels = channels,
    selected = selected,
    isConfigured = url != null,
    onSelectChannel = { selected = it },
    onOpenSettings = onOpenSettings,
    modifier = modifier,
    statusMessage = when (val state = loadState) {
      IptvLoadState.Loading -> "Loading playlist?"
      is IptvLoadState.Error -> state.message
      else -> null
    },
    isLoading = loadState is IptvLoadState.Loading,
    fullscreen = fullscreen,
    onToggleFullscreen = onToggleFullscreen,
    epg = epg,
    onRefresh = { refreshNonce += 1 },
    initialFavourites = favourites,
    initialRecents = recents,
    onFavouritesChanged = { favourites = it; store.saveFavourites(it) },
    onRecentsChanged = { recents = it; store.saveRecents(it) },
  )
  // Fallback when Back is not delivered to the player root (e.g. focus on an overlay row).
  if (fullscreen && onToggleFullscreen != null) {
    BackHandler { onToggleFullscreen() }
  }
}

/** Gaming tab: auto-wakes the Ethernet-docked Steam Deck and switches to its HDMI input. */
@Composable
fun GamingTab(
  inputs: List<InputSource>,
  onSwitchInput: (String) -> Unit,
  onOpenSettings: () -> Unit,
  modifier: Modifier = Modifier,
) {
  val context = LocalContext.current.applicationContext
  val config = remember { SteamDeckWaker.readConfig(context) }
  val scope = rememberCoroutineScope()
  // The Steam Deck dock is connected to the TV's HDMI 4 input; use it as the
  // default destination until overridden in Settings.
  val hdmiKey = config.hdmiInput.ifBlank { "HDMI 4" }.trim()
  val hdmiLabel = remember(hdmiKey) {
    val match = Regex("(?i)^hdmi\\s*(\\d+)$").find(hdmiKey)
    if (match != null) "HDMI ${match.groupValues[1]}" else hdmiKey
  }
  val isConfigured = config.macAddress != null
  fun resolveInputId(): String? {
    return inputs.firstOrNull { it.id == hdmiKey }?.id
      ?: inputs.firstOrNull { it.name.equals(hdmiLabel, ignoreCase = true) }?.id
      ?: inputs.firstOrNull { it.name.startsWith(hdmiLabel, ignoreCase = true) }?.id
      ?: inputs.firstOrNull { it.name.equals(hdmiKey, ignoreCase = true) }?.id
  }
  fun initialState(): GamingUiState = if (!isConfigured) {
    GamingUiState.NotConfigured(
      missingMac = true,
      missingHdmi = false,
      mac = null,
      ip = config.ipAddress,
      hdmiDestination = hdmiLabel,
    )
  } else {
    GamingUiState.Sleeping(config.macAddress, config.ipAddress, hdmiLabel)
  }
  var state by remember { mutableStateOf(initialState()) }

  fun wakeAndPlay() {
    if (!isConfigured || state is GamingUiState.Waking) return
    scope.launch {
      val mac = config.macAddress
      val ip = config.ipAddress
      val base = Triple(mac, ip, hdmiLabel)
      state = GamingUiState.Waking(base.first, base.second, base.third)
      val subnet = ip?.let { SteamDeckWaker.broadcastAddress(it) }
      when (val result = SteamDeckWaker.wake(mac!!, subnet)) {
        is Failure -> state = GamingUiState.Error(result.message, base.first, base.second, base.third)
        Success -> {
          val online = if (ip != null) SteamDeckWaker.waitForOnline(ip) else true
          if (online) {
            resolveInputId()?.let(onSwitchInput)
            state = GamingUiState.Online(base.first, base.second, base.third)
          } else {
            state = GamingUiState.Error(
              "Steam Deck did not come online within 45 seconds. Make sure it is in Sleep with the Ethernet dock connected and Wake-on-LAN enabled.",
              base.first, base.second, base.third,
            )
          }
        }
      }
    }
  }

  LaunchedEffect(Unit) {
    if (isConfigured) wakeAndPlay()
  }
  GamingScreen(
    state = state,
    onWake = ::wakeAndPlay,
    onSwitchToHdmi = { resolveInputId()?.let(onSwitchInput) },
    onOpenSettings = onOpenSettings,
    modifier = modifier,
  )
}

/** Insights tab: local TV usage plus TMDB trending movies/TV for Global, US and China. */
@Composable
fun InsightsTab(modifier: Modifier = Modifier) {
  val d = LocalLauncherDimens.current
  val context = LocalContext.current.applicationContext
  val usage by rememberUsageInsights()
  val client = remember { TmdbClient(context) }
  val weatherClient = remember { WeatherClient(context) }
  var weather by remember { mutableStateOf<WeatherResult>(WeatherResult.Loading) }
  var weatherNonce by remember { mutableStateOf(0) }
  LaunchedEffect(weatherNonce) {
    weather = WeatherResult.Loading
    weather = weatherClient.fetchWeather(forceRefresh = weatherNonce > 0)
  }
  var region by remember { mutableStateOf(TrendingRegion.GLOBAL) }
  var mediaType by remember { mutableStateOf(MediaType.MOVIE) }
  var period by remember { mutableStateOf(com.speedtv.launcher.runtime.data.trending.TrendingPeriod.WEEK) }
  var sort by remember { mutableStateOf(com.speedtv.launcher.runtime.data.trending.TrendingSort.POPULAR) }
  var category by remember { mutableStateOf(com.speedtv.launcher.runtime.data.trending.TrendingCategory.ALL) }
  var selectedItem by remember { mutableStateOf<com.speedtv.launcher.runtime.data.trending.TrendingItem?>(null) }
  var trending by remember { mutableStateOf<TrendingResult>(TrendingResult.Loading) }
  var refreshNonce by remember { mutableStateOf(0) }
  LaunchedEffect(region, mediaType, period, sort, category, refreshNonce) {
    trending = TrendingResult.Loading
    trending = client.fetchTrending(region, mediaType, period, sort, category)
  }
  LaunchedEffect(trending) {
    val items = (trending as? TrendingResult.Success)?.items.orEmpty()
    if (selectedItem == null || items.none { it.id == selectedItem?.id }) selectedItem = items.firstOrNull()
  }
  // Full detail page opened with OK on a poster; Back returns to the Insights scroll page.
  var detailItem by remember { mutableStateOf<com.speedtv.launcher.runtime.data.trending.TrendingItem?>(null) }
  var details by remember { mutableStateOf<TrendingDetailsResult>(TrendingDetailsResult.Loading) }
  val detailsLoader = remember {
    TrendingDetailsLoader(HttpUrlConnectionTransport()) { TmdbSettings.readApiKey(context) }
  }
  LaunchedEffect(detailItem) {
    val item = detailItem
    if (item == null) {
      details = TrendingDetailsResult.Loading
    } else {
      details = TrendingDetailsResult.Loading
      details = detailsLoader.load(item)
    }
  }
  var usageFocused by remember { mutableStateOf(false) }
  var previewFocused by remember { mutableStateOf(false) }

  val openDetail = detailItem
  if (openDetail != null) {
    BackHandler { detailItem = null }
    Column(modifier.padding(top = d.space2, bottom = d.space6)) {
      TrendingDetailPage(
        item = openDetail,
        state = details,
        onBack = { detailItem = null },
      )
    }
  } else Column(
    modifier
      .verticalScroll(rememberScrollState())
      .padding(top = d.space2, bottom = d.space6),
  ) {
    androidx.compose.material3.Text("Insights", style = LauncherTextStyles.sectionTitle, color = com.speedtv.launcher.ui.theme.TextPrimary)
    Spacer(Modifier.height(d.space4))
    WeatherSection(
      state = weather,
      onRefresh = {
        weatherClient.clearCache()
        weatherNonce += 1
      },
      modifier = Modifier.fillMaxWidth(),
    )
    Spacer(Modifier.height(d.space6))
    // InsightsUsageContent is designed for a bounded screen; give it a fixed
    // slot inside the scrolling Insights page so its charts lay out properly.
    // Focusable as one stop so D-pad Up from Trending (or Down from Weather) scrolls this
    // whole usage block cleanly into view instead of jumping straight to the toolbar.
    Box(
      Modifier
        .fillMaxWidth()
        .height(410.dp * d.scale)
        .onFocusChanged { usageFocused = it.isFocused }
        .focusable()
        .dottedFocusBorder(
          visible = usageFocused,
          color = com.speedtv.launcher.ui.theme.TextPrimary,
          cornerRadius = d.widgetRadius,
          dotDiameter = 3.dp * d.scale,
          inset = 2.dp * d.scale,
        ),
    ) {
      InsightsUsageContent(usage, Modifier.fillMaxSize())
    }
    Spacer(Modifier.height(d.space6))
    TrendingSection(
      region = region,
      mediaType = mediaType,
      state = trending,
      onRegionChange = { region = it },
      onMediaTypeChange = { mediaType = it },
      modifier = Modifier.fillMaxWidth(),
      period = period,
      sort = sort,
      category = category,
      onPeriodChange = { period = it },
      onSortChange = { sort = it },
      onCategoryChange = { category = it },
      onItemFocused = { selectedItem = it },
      onItemOpen = { detailItem = it },
      onRefresh = {
        client.clearCache()
        detailsLoader.clearCache()
        selectedItem = null
        refreshNonce += 1
      },
    )
    // Detail panel for the focused poster: lets the single poster row feel like
    // a browsable catalog with synopsis, score, year and category.
    selectedItem?.let { item ->
      Spacer(Modifier.height(d.space4))
      Column(
        Modifier
          .fillMaxWidth()
          .clip(androidx.compose.foundation.shape.RoundedCornerShape(d.widgetRadius))
          .background(com.speedtv.launcher.ui.theme.RaisedSurface)
          .onFocusChanged { previewFocused = it.isFocused }
          .focusable()
          .dottedFocusBorder(
            visible = previewFocused,
            color = com.speedtv.launcher.ui.theme.TextPrimary,
            cornerRadius = d.widgetRadius,
            dotDiameter = 3.dp * d.scale,
            inset = 2.dp * d.scale,
          )
          .padding(d.space5),
      ) {
        com.speedtv.launcher.ui.components.SectionHeading(
          item.title,
          "${item.mediaType.toggleLabel} · ${item.year ?: "Year N/A"} · TMDB ${item.ratingLabel}",
        )
        Spacer(Modifier.height(d.space2))
        androidx.compose.material3.Text(
          item.overview.takeIf { it.isNotBlank() } ?: "No synopsis available for this title.",
          style = LauncherTextStyles.body,
          color = com.speedtv.launcher.ui.theme.TextSecondary,
          maxLines = 4,
        )
        Spacer(Modifier.height(d.space3))
        androidx.compose.material3.Text(
          "PRESS OK ON A POSTER TO OPEN FULL MOVIE DETAILS",
          style = LauncherTextStyles.metadata.copy(letterSpacing = 1.2.sp),
          color = com.speedtv.launcher.ui.theme.TextMuted,
        )
      }
    }
  }
}
