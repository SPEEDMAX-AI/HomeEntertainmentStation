package com.speedtv.launcher.ui.iptv

import android.view.ViewGroup
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.focusable
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.media3.common.MediaItem
import androidx.media3.common.MimeTypes
import androidx.media3.common.PlaybackException
import androidx.media3.common.Player
import androidx.media3.datasource.DefaultDataSource
import androidx.media3.exoplayer.ExoPlayer
import androidx.media3.exoplayer.hls.HlsMediaSource
import androidx.media3.exoplayer.source.MediaSource
import androidx.media3.datasource.DefaultHttpDataSource
import androidx.media3.exoplayer.source.DefaultMediaSourceFactory
import androidx.media3.ui.AspectRatioFrameLayout
import androidx.media3.ui.PlayerView
import com.speedtv.launcher.runtime.data.iptv.IptvChannel
import com.speedtv.launcher.runtime.data.iptv.IptvConfig
import com.speedtv.launcher.runtime.data.iptv.XmltvParser
import com.speedtv.launcher.runtime.data.iptv.IptvLocalStore
import com.speedtv.launcher.runtime.data.iptv.EpgProgramme
import com.speedtv.launcher.runtime.data.iptv.CachedIptvPlaylist
import com.speedtv.launcher.runtime.data.iptv.EpgGuide
import com.speedtv.launcher.runtime.data.iptv.M3uParser
import com.speedtv.launcher.ui.theme.FocusIvory
import com.speedtv.launcher.ui.theme.Outline
import com.speedtv.launcher.ui.theme.RaisedSurface
import com.speedtv.launcher.ui.theme.SpeedRed
import com.speedtv.launcher.ui.theme.TextInverse
import com.speedtv.launcher.ui.theme.TextMuted
import com.speedtv.launcher.ui.theme.TextPrimary
import com.speedtv.launcher.ui.theme.TextSecondary
import com.speedtv.launcher.ui.theme.TextSubtle
import java.io.ByteArrayOutputStream
import java.io.IOException
import java.io.InputStream
import java.net.HttpURLConnection
import java.net.SocketTimeoutException
import java.net.URL
import java.net.UnknownHostException
import java.nio.charset.Charset
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.withContext

// ---------------------------------------------------------------------------------------------
// Playlist loading
// ---------------------------------------------------------------------------------------------

/** Result of loading + parsing the configured IPTV playlist (and optional EPG). */
sealed interface IptvLoadState {
  /** No playlist URL configured. */
  data object Idle : IptvLoadState

  /** Playlist is being fetched/parsed. */
  data object Loading : IptvLoadState

  /** Playlist fetched and parsed (may be empty if the playlist had no valid entries). */
  data class Success(
    val channels: List<IptvChannel>,
    val epg: EpgGuide? = null,
    val epgUrl: String? = null,
    val fromCache: Boolean = false,
  ) : IptvLoadState

  /** Fetching/parsing failed; [message] is user-presentable. */
  data class Error(val message: String, val retryAfterSeconds: Int? = null) : IptvLoadState
}

/** Raised when the self-hosted IPTV backend answers 503 while it is still initializing. */
class IptvServiceUnavailableException(val retryAfterSeconds: Int?) : IOException("IPTV service is initializing (503)")

/**
 * Fetches and parses the M3U playlist + XMLTV EPG on [Dispatchers.IO] whenever the URL or
 * [refreshNonce] changes. Cached channels are shown immediately (fresh for 6h) and refreshed in
 * the background; 503 responses are retried automatically after Retry-After (max 3 attempts).
 */
@Composable
fun rememberIptvChannels(
  playlistUrl: String?,
  epgUrl: String? = null,
  refreshNonce: Int = 0,
): IptvLoadState {
  val appContext = LocalContext.current.applicationContext
  val explicitEpg = epgUrl?.trim()?.takeIf { it.isNotEmpty() }
  val key = "${playlistUrl?.trim().orEmpty()}|${explicitEpg.orEmpty()}|$refreshNonce"
  val urls = IptvConfig.parsePlaylistUrls(playlistUrl?.trim().orEmpty())
  val state = produceState<IptvLoadState>(
    initialValue = if (urls.isEmpty()) IptvLoadState.Idle else IptvLoadState.Loading,
    key,
  ) {
    if (urls.isEmpty()) {
      value = IptvLoadState.Idle
      return@produceState
    }
    val store = IptvLocalStore(appContext)
    val urlsKey = urls.joinToString("\n")
    val force = refreshNonce > 0
    withContext(Dispatchers.IO) {
      val now = System.currentTimeMillis()
      val cached = store.readPlaylist(urlsKey)
      val cacheFresh = !force && cached != null &&
        now - cached.fetchedAtMs in 0 until IptvLocalStore.PLAYLIST_TTL_MS
      var channels: List<IptvChannel>? = cached?.channels
      var headerEpgUrl: String? = cached?.epgUrl
      var fromCache = cached != null
      var error: Throwable? = null

      if (channels != null) {
        value = IptvLoadState.Success(channels, epg = null, epgUrl = explicitEpg ?: headerEpgUrl, fromCache = true)
      } else {
        value = IptvLoadState.Loading
      }

      if (force || !cacheFresh) {
        try {
          var attempt = 0
          while (true) {
            try {
              val result = IptvPlaylistLoader.loadAllDetailed(urls)
              channels = result.channels
              headerEpgUrl = result.epgUrl ?: headerEpgUrl
              fromCache = false
              store.writePlaylist(
                CachedIptvPlaylist(urlsKey, System.currentTimeMillis(), result.epgUrl, result.channels),
              )
              break
            } catch (unavailable: IptvServiceUnavailableException) {
              attempt++
              if (attempt >= 3) throw unavailable
              delay((unavailable.retryAfterSeconds ?: 30).coerceIn(1, 30) * 1000L)
            }
          }
        } catch (cancelled: CancellationException) {
          throw cancelled
        } catch (e: Throwable) {
          error = e
        }
      }

      val finalChannels = channels
      if (finalChannels == null) {
        value = IptvLoadState.Error(
          friendlyPlaylistError(error ?: IOException("No playlist data")),
          retryAfterSeconds = (error as? IptvServiceUnavailableException)?.retryAfterSeconds,
        )
        return@withContext
      }
      val effectiveEpgUrl = explicitEpg ?: headerEpgUrl?.takeIf { it.isNotBlank() }
      value = IptvLoadState.Success(finalChannels, epg = null, epgUrl = effectiveEpgUrl, fromCache = fromCache)
      val guide = IptvEpgLoader.load(store, effectiveEpgUrl, force)
      if (guide != null) {
        value = IptvLoadState.Success(finalChannels, epg = guide, epgUrl = effectiveEpgUrl, fromCache = fromCache)
      }
    }
  }
  return state.value
}

/** Loads the XMLTV guide (cached for 12h, 60s read timeout; failures keep the previous cache). */
object IptvEpgLoader {
  const val MAX_EPG_BYTES: Int = 96 * 1024 * 1024
  const val EPG_READ_TIMEOUT_MS: Int = 60_000

  suspend fun load(
    store: IptvLocalStore,
    epgUrl: String?,
    force: Boolean,
    nowMs: Long = System.currentTimeMillis(),
  ): EpgGuide? {
    if (epgUrl.isNullOrBlank()) return null
    val cached = store.readEpg(epgUrl)
    val fresh = cached != null && nowMs - cached.second in 0 until IptvLocalStore.EPG_TTL_MS
    if (!force && fresh && cached != null) {
      return runCatching { XmltvParser.parse(cached.first) }.getOrNull()
    }
    val fetched = runCatching {
      IptvPlaylistLoader.fetchText(
        epgUrl,
        maxBytes = MAX_EPG_BYTES,
        readTimeoutMs = EPG_READ_TIMEOUT_MS,
      )
    }.getOrNull()
    if (fetched != null) {
      runCatching { store.writeEpg(epgUrl, fetched, nowMs) }
      return runCatching { XmltvParser.parse(fetched) }.getOrNull()
    }
    return cached?.let { runCatching { XmltvParser.parse(it.first) }.getOrNull() }
  }
}

/**
 * Blocking HTTP(S) fetch + parse helper (no Android or third-party dependencies).
 * Call from an IO dispatcher.
 */
object IptvPlaylistLoader {
  const val MAX_PLAYLIST_BYTES: Int = 16 * 1024 * 1024
  const val CONNECT_TIMEOUT_MS: Int = 15_000
  const val READ_TIMEOUT_MS: Int = 30_000
  private const val MAX_REDIRECTS = 5

  /** Browser-like UA expected by the self-hosted iPTV subscription service. */
  const val USER_AGENT: String =
    "Mozilla/5.0 (Linux; Android 14; Google TV) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0 Safari/537.36"

  data class IptvPlaylistResult(val channels: List<IptvChannel>, val epgUrl: String?)

  @Throws(IOException::class)
  fun load(url: String, maxBytes: Int = MAX_PLAYLIST_BYTES): List<IptvChannel> =
    loadAll(listOf(url), maxBytes)

  /** Compatibility wrapper returning only channels. */
  @Throws(IOException::class)
  fun loadAll(urls: List<String>, maxBytes: Int = MAX_PLAYLIST_BYTES): List<IptvChannel> =
    loadAllDetailed(urls, maxBytes).channels

  /**
   * Loads several playlists (M3U or TXT genre lists) and merges them in order. A failing
   * source is skipped as long as at least one other source loads; ids stay unique across
   * sources. Only http(s) channels are kept (ExoPlayer cannot play rtmp/rtsp entries) and the
   * first `x-tvg-url` found in an M3U header is returned as the default EPG URL.
   */
  @Throws(IOException::class)
  fun loadAllDetailed(urls: List<String>, maxBytes: Int = MAX_PLAYLIST_BYTES): IptvPlaylistResult {
    if (urls.isEmpty()) return IptvPlaylistResult(emptyList(), null)
    val loaded = ArrayList<Triple<Boolean, String, List<IptvChannel>>>()
    var headerEpgUrl: String? = null
    var lastError: IOException? = null
    for (url in urls) {
      val text = try {
        fetchText(url, maxBytes)
      } catch (e: IOException) {
        lastError = e
        continue
      }
      // A standard #EXTM3U playlist is treated as the "live TV" source; genre TXT lists
      // (mostly VOD/loop channels) are ordered after it.
      val isLiveM3u = text.trimStart('\uFEFF', ' ', '\n', '\r', '\t').startsWith("#EXTM3U", ignoreCase = true)
      if (isLiveM3u && headerEpgUrl == null) headerEpgUrl = M3uParser.parseEpgUrl(text)
      val playable = M3uParser.parse(text).filter { isHttpStreamUrl(it.streamUrl) }
      loaded += Triple(isLiveM3u, sourceLabel(url), playable)
    }
    if (loaded.isEmpty()) throw lastError ?: IOException("No playlists could be loaded")
    // Live M3U sources first, then TXT genre lists (original order preserved within each group).
    val ordered = loaded.filter { it.first } + loaded.filter { !it.first }
    val merged = ArrayList<IptvChannel>()
    val usedIds = HashSet<String>()
    for ((_, label, channels) in ordered) {
      channels.forEach { channel ->
        var id = channel.id
        var suffix = 2
        while (!usedIds.add(id)) {
          id = "${channel.id}-$suffix"
          suffix++
        }
        merged += channel.copy(id = id, source = label)
      }
    }
    return IptvPlaylistResult(merged, headerEpgUrl)
  }

  fun isHttpStreamUrl(url: String): Boolean {
    val trimmed = url.trim()
    return trimmed.startsWith("http://", ignoreCase = true) || trimmed.startsWith("https://", ignoreCase = true)
  }

  /**
   * True when ExoPlayer should use HlsMediaSource: explicit m3u8 URLs and extension-less
   * endpoints (e.g. the iPTV short-id URLs that 302 to an HLS stream).
   */
  fun isHlsStreamUrl(streamUrl: String): Boolean {
    if (!isHttpStreamUrl(streamUrl)) return false
    val path = runCatching { URL(streamUrl.trim()).path }.getOrNull()?.lowercase().orEmpty()
    if (path.contains("m3u8")) return true
    val last = path.substringAfterLast('/')
    if (!last.contains('.')) return true
    val ext = last.substringAfterLast('.')
    return ext == "m3u" || ext == "m3u8"
  }

  /** Short display label for a playlist link: its host without "www.". */
  fun sourceLabel(url: String): String = runCatching {
    java.net.URL(url.trim()).host.removePrefix("www.").takeIf { it.isNotBlank() }
  }.getOrNull() ?: url.trim()

  /** Downloads the playlist / EPG body as text, following up to [MAX_REDIRECTS] redirects. */
  @Throws(IOException::class)
  fun fetchText(
    url: String,
    maxBytes: Int = MAX_PLAYLIST_BYTES,
    readTimeoutMs: Int = READ_TIMEOUT_MS,
    connectTimeoutMs: Int = CONNECT_TIMEOUT_MS,
  ): String {
    var current = URL(url.trim())
    var redirects = 0

    while (true) {
      val connection = current.openConnection() as? HttpURLConnection
        ?: throw IOException("Unsupported playlist URL")
      try {
        connection.connectTimeout = connectTimeoutMs
        connection.readTimeout = readTimeoutMs
        connection.instanceFollowRedirects = false
        connection.requestMethod = "GET"
        connection.setRequestProperty("User-Agent", USER_AGENT)
        connection.setRequestProperty("Accept", "*/*")
        // Ask for an identity body so the byte limit applies to the actual payload.
        connection.setRequestProperty("Accept-Encoding", "identity")

        val status = connection.responseCode
        if (status in 300..399 && status != 304) {
          val location = connection.getHeaderField("Location")?.trim().orEmpty()
          if (location.isEmpty()) throw IOException("Server returned HTTP $status without a redirect target")
          redirects++
          if (redirects > MAX_REDIRECTS) throw IOException("Too many redirects")
          val next = URL(current, location)
          if (!next.protocol.equals("http", ignoreCase = true) && !next.protocol.equals("https", ignoreCase = true)) {
            throw IOException("Unsupported redirect target")
          }
          current = next
          continue
        }
        if (status == 503) {
          val retryAfter = connection.getHeaderField("Retry-After")?.trim()?.toIntOrNull()
          throw IptvServiceUnavailableException(retryAfter)
        }
        if (status !in 200..299) throw IOException("Server returned HTTP $status")

        val declaredCharset = charsetFromContentType(connection.contentType)
        val bytes = connection.inputStream.use { readLimited(it, maxBytes) }
        return decodeBody(bytes, declaredCharset)
      } finally {
        connection.disconnect()
      }
    }
  }

  /**
   * Single-channel probe used only after playback fails: the self-hosted service can answer a
   * channel request with a JSON/plain-text notice (copyright restriction, batch probing, ...).
   * Never called for lists (avoids triggering the server's anti-probing protection).
   */
  fun probeStreamError(streamUrl: String): String? {
    val connection = runCatching { URL(streamUrl.trim()).openConnection() as? HttpURLConnection }.getOrNull()
      ?: return null
    return try {
      connection.connectTimeout = 5_000
      connection.readTimeout = 5_000
      connection.instanceFollowRedirects = true
      connection.requestMethod = "GET"
      connection.setRequestProperty("User-Agent", USER_AGENT)
      connection.setRequestProperty("Accept", "*/*")
      val stream = if (connection.responseCode in 200..299) connection.inputStream else connection.errorStream
      val bytes = stream?.use { input ->
        val out = ByteArrayOutputStream()
        val buffer = ByteArray(4096)
        var total = 0
        while (total < 16 * 1024) {
          val read = input.read(buffer, 0, minOf(buffer.size, 16 * 1024 - total))
          if (read <= 0) break
          out.write(buffer, 0, read)
          total += read
        }
        out.toByteArray()
      } ?: return null
      extractServerErrorMessage(String(bytes, Charsets.UTF_8), connection.contentType)
    } catch (_: Exception) {
      null
    } finally {
      runCatching { connection.disconnect() }
    }
  }

  /** Extracts a user-facing notice from a JSON or plain-text stream error response. */
  fun extractServerErrorMessage(body: String, contentType: String?): String? {
    val trimmed = body.trim()
    if (trimmed.isEmpty()) return null
    if (trimmed.startsWith("#")) return null // HLS/manifest body
    if (trimmed.startsWith("<")) return null // HTML error page
    if (trimmed.startsWith("{") || trimmed.startsWith("[")) {
      val parsed = runCatching {
        com.speedtv.launcher.runtime.data.trending.TmdbJson.parseObject(trimmed)
      }.getOrNull() ?: return null
      val message = findJsonMessage(parsed, depth = 0)
      return message?.trim()?.take(240)?.takeIf { it.isNotEmpty() }
    }
    val plain = trimmed.replace(Regex("\\s+"), " ").trim()
    if (plain.isEmpty() || plain.length > 240) return null
    return plain
  }

  private fun findJsonMessage(value: Any?, depth: Int): String? {
    if (depth > 6) return null
    when (value) {
      is String -> return value.takeIf { it.isNotBlank() }
      is Map<*, *> -> {
        for (key in listOf("message", "msg", "error", "errMsg", "detail", "title")) {
          val found = value.entries.firstOrNull { (k, _) -> (k as? String)?.equals(key, ignoreCase = true) == true }?.value
          when (found) {
            is String -> if (found.isNotBlank()) return found
            is Map<*, *>, is List<*> -> findJsonMessage(found, depth + 1)?.let { return it }
          }
        }
        for (entry in value.values) {
          if (entry is Map<*, *> || entry is List<*>) findJsonMessage(entry, depth + 1)?.let { return it }
        }
      }
      is List<*> -> for (entry in value) findJsonMessage(entry, depth + 1)?.let { return it }
    }
    return null
  }

  private fun readLimited(input: InputStream, maxBytes: Int): ByteArray {
    val out = ByteArrayOutputStream()
    val buffer = ByteArray(16 * 1024)
    var total = 0
    while (true) {
      val read = input.read(buffer)
      if (read == -1) break
      total += read
      if (total > maxBytes) {
        throw IOException("Response is too large (over ${maxBytes / (1024 * 1024)} MB)")
      }
      out.write(buffer, 0, read)
    }
    return out.toByteArray()
  }

  private fun charsetFromContentType(contentType: String?): Charset? {
    val raw = contentType
      ?.split(';')
      ?.asSequence()
      ?.map { it.trim() }
      ?.firstOrNull { it.startsWith("charset=", ignoreCase = true) }
      ?.substringAfter('=')
      ?.trim()
      ?.trim('"')
      ?.takeIf { it.isNotEmpty() }
      ?: return null
    return runCatching { Charset.forName(raw) }.getOrNull()
  }

  private fun decodeBody(bytes: ByteArray, declaredCharset: Charset?): String {
    if (declaredCharset != null) return String(bytes, declaredCharset)
    val utf8 = String(bytes, Charsets.UTF_8)
    if (utf8.indexOf('\uFFFD') < 0) return utf8
    // Many Chinese IPTV panels still serve GBK/GB18030 playlists without a charset header.
    val gb = runCatching { String(bytes, Charset.forName("GB18030")) }.getOrNull()
    return if (gb != null && gb.indexOf('\uFFFD') < 0) gb else utf8
  }
}

private fun friendlyPlaylistError(error: Throwable): String = when (error) {
  is IptvServiceUnavailableException -> {
    val seconds = error.retryAfterSeconds
    if (seconds != null && seconds > 0) "IPTV service is initializing. Retry in about ${seconds}s." else "IPTV service is initializing. Please retry shortly."
  }
  is SocketTimeoutException -> "Playlist request timed out. Check the URL and network."
  is UnknownHostException -> "Cannot reach the playlist server. Check the network and URL."
  is IOException -> "Could not load playlist: ${error.message ?: "network error"}"
  else -> "Could not load playlist: ${error.message ?: error.javaClass.simpleName}"
}

// ---------------------------------------------------------------------------------------------
// Screen
// ---------------------------------------------------------------------------------------------

/**
 * Full-screen IPTV player + channel browser. Self-contained: owns its ExoPlayer and focus.
 *
 * Integration contract:
 *  - Compose this only while the IPTV tab is active. The ExoPlayer is created in
 *    `remember` and released in `DisposableEffect`, so leaving the tab stops playback.
 *  - Pass `channels` from [rememberIptvChannels] (or an empty list while loading/unconfigured),
 *    `selected` = the channel chosen via [onSelectChannel], `isConfigured` = URL is present,
 *    and `statusMessage` = loading/error text to show while there is nothing to play.
 *  - D-pad: OK/Menu opens the channel list, Back closes it (Back is NOT consumed when the list
 *    is already closed, so the host can use it for tab navigation); Menu on a channel toggles
 *    favourite.
 */
@Composable
fun IptvPlayerScreen(
  channels: List<IptvChannel>,
  selected: IptvChannel?,
  isConfigured: Boolean,
  onSelectChannel: (IptvChannel) -> Unit,
  onOpenSettings: () -> Unit,
  modifier: Modifier = Modifier,
  statusMessage: String? = null,
  isLoading: Boolean = false,
  fullscreen: Boolean = false,
  onToggleFullscreen: (() -> Unit)? = null,
  epg: EpgGuide? = null,
  onRefresh: (() -> Unit)? = null,
  initialFavourites: List<String> = emptyList(),
  initialRecents: List<String> = emptyList(),
  onFavouritesChanged: (List<String>) -> Unit = {},
  onRecentsChanged: (List<String>) -> Unit = {},
) {
  val hasChannels = channels.isNotEmpty()
  val canBrowse = isConfigured && hasChannels

  var showList by remember { mutableStateOf(selected == null) }
  var filter by rememberSaveable { mutableStateOf(ChannelFilter.ALL) }
  var sourceFilter by rememberSaveable { mutableStateOf<String?>(null) }
  var favourites by rememberSaveable { mutableStateOf(initialFavourites) }
  var recents by rememberSaveable { mutableStateOf(initialRecents) }
  val favouriteIds = remember(favourites) { favourites.toSet() }
  LaunchedEffect(favourites) { onFavouritesChanged(favourites) }
  LaunchedEffect(recents) { onRecentsChanged(recents) }
  // Recompute "on now" every 30 seconds for the EPG programme labels.
  val nowMs by produceState(System.currentTimeMillis()) {
    while (true) {
      delay(30_000L)
      value = System.currentTimeMillis()
    }
  }
  // Distinct playlist sources (by host) so channels from every configured link are reachable.
  val sources = remember(channels) { channels.mapNotNull { it.source }.distinct() }
  // Default to the first (live M3U) source; ALL SOURCES and other playlists stay one chip away.
  var sourceDefaultApplied by rememberSaveable { mutableStateOf(false) }
  LaunchedEffect(sources) {
    if (!sourceDefaultApplied && sources.isNotEmpty()) {
      sourceFilter = sources.first()
      sourceDefaultApplied = true
    }
  }
  val sourceChannels = remember(channels, sourceFilter) {
    if (sourceFilter == null) channels else channels.filter { it.source == sourceFilter }
  }
  val rows = remember(sourceChannels, filter, favouriteIds, recents) {
    buildChannelRows(sourceChannels, filter, favouriteIds, recents)
  }

  val rootFocus = remember { FocusRequester() }
  val targetFocus = remember { FocusRequester() }
  val actionFocus = remember { FocusRequester() }
  val listState = rememberLazyListState()
  var focusRequestId by remember { mutableStateOf<String?>(null) }
  var refocusChannelId by remember { mutableStateOf<String?>(null) }
  var attempt by remember { mutableStateOf(0) }
  var swallowBackUp by remember { mutableStateOf(false) }

  // A new (or cleared) selection always dismisses the list; no selection means pick a channel.
  LaunchedEffect(selected?.id) { showList = selected == null }

  // Move D-pad focus where the user needs it: a list row, the root player, or the action button.
  LaunchedEffect(showList, canBrowse, selected?.id) {
    if (!canBrowse) {
      focusRequestId = null
      return@LaunchedEffect
    }
    if (showList) {
      withFrameNanos { } // let the list enter composition and measure once
      val selectedIndex = rows.indexOfFirst { it is ChannelRow.Item && it.channel.id == selected?.id }
      val index = if (selectedIndex >= 0) selectedIndex else rows.indexOfFirst { it is ChannelRow.Item }
      val row = rows.getOrNull(index) as? ChannelRow.Item ?: return@LaunchedEffect
      focusRequestId = row.channel.id
      runCatching { listState.scrollToItem(index) }
      for (attempt in 0 until 3) {
        withFrameNanos { }
        if (runCatching { targetFocus.requestFocus() }.isSuccess) break
      }
      if (focusRequestId == row.channel.id) focusRequestId = null
    } else {
      focusRequestId = null
      withFrameNanos { }
      runCatching { rootFocus.requestFocus() }
    }
  }

  // After un-favouriting inside the Favourites view the focused row disappears; hand focus to
  // the next remaining row so D-pad navigation is never stranded without a focused item.
  LaunchedEffect(refocusChannelId) {
    val id = refocusChannelId ?: return@LaunchedEffect
    val index = rows.indexOfFirst { it is ChannelRow.Item && it.channel.id == id }
    if (index < 0) {
      refocusChannelId = null
      return@LaunchedEffect
    }
    focusRequestId = id
    runCatching { listState.scrollToItem(index) }
    for (i in 0 until 4) {
      withFrameNanos { }
      if (runCatching { targetFocus.requestFocus() }.isSuccess) break
    }
    if (focusRequestId == id) focusRequestId = null
    refocusChannelId = null
  }

  val needsAction = !canBrowse
  LaunchedEffect(needsAction, statusMessage, isLoading) {
    if (needsAction) {
      withFrameNanos { }
      runCatching { actionFocus.requestFocus() }
    }
  }

  Box(
    modifier = modifier
      .fillMaxSize()
      .background(Color.Black)
      .focusRequester(rootFocus)
      .focusable()
      .onPreviewKeyEvent { event ->
        val isBack = event.key == Key.Back || event.key == Key.Escape
        if (isBack) {
          // Close the list (or leave fullscreen) on Back-UP, not Back-DOWN: keeping the
          // key's Up event consumed as well stops the host activity's back dispatcher
          // from leaving the IPTV tab accidentally.
          if (event.type == KeyEventType.KeyDown) {
            if (showList) {
              swallowBackUp = true
              return@onPreviewKeyEvent true
            }
            if (fullscreen && onToggleFullscreen != null) {
              swallowBackUp = true
              onToggleFullscreen()
              return@onPreviewKeyEvent true
            }
            return@onPreviewKeyEvent false
          }
          if (event.type == KeyEventType.KeyUp && swallowBackUp) {
            swallowBackUp = false
            showList = false
            return@onPreviewKeyEvent true
          }
          return@onPreviewKeyEvent false
        }
        if (event.type != KeyEventType.KeyDown) return@onPreviewKeyEvent false
        if (canBrowse && !showList &&
          (event.key == Key.DirectionCenter || event.key == Key.Enter || event.key == Key.NumPadEnter || event.key == Key.Menu)
        ) {
          showList = true
          return@onPreviewKeyEvent true
        }
        false
      },
  ) {
    if (canBrowse) {
      if (selected != null) {
        IptvPlayerPane(channel = selected, attempt = attempt, modifier = Modifier.fillMaxSize())
      }

      // Channel name / group / EPG pill (top-start).
      Column(
        modifier = Modifier
          .align(Alignment.TopStart)
          .padding(24.dp)
          .clip(RoundedCornerShape(12.dp))
          .background(Color(0xB3000000))
          .padding(horizontal = 18.dp, vertical = 10.dp),
        verticalArrangement = Arrangement.spacedBy(4.dp),
      ) {
        Row(
          verticalAlignment = Alignment.CenterVertically,
          horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
          if (selected != null) {
            Text(
              text = selected.name,
              color = TextPrimary,
              fontSize = 18.sp,
              fontWeight = FontWeight.SemiBold,
              maxLines = 1,
              overflow = TextOverflow.Ellipsis,
              modifier = Modifier.widthIn(max = 520.dp),
            )
            if (selected.group.isNotBlank()) {
              Text(
                text = selected.group,
                color = TextSecondary,
                fontSize = 14.sp,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.widthIn(max = 260.dp),
              )
            }
          } else {
            Text(
              text = "Choose a channel",
              color = TextPrimary,
              fontSize = 18.sp,
              fontWeight = FontWeight.SemiBold,
            )
          }
        }
        if (selected != null && epg != null) {
          val current = epg.current(selected, nowMs)
          val next = epg.next(selected, nowMs)
          if (current != null || next != null) {
            Text(
              text = "???: ${current?.let { "${it.title} (${epgTimeRange(it)})" } ?: "--"}  ?  ???: ${next?.title ?: "--"}",
              color = TextSecondary,
              fontSize = 13.sp,
              maxLines = 1,
              overflow = TextOverflow.Ellipsis,
              modifier = Modifier.widthIn(max = 640.dp),
            )
          }
        }
      }

      // Top-right: Fullscreen toggle button (focusable, OK/tap) and optional status pill.
      Column(
        modifier = Modifier.align(Alignment.TopEnd).padding(24.dp),
        horizontalAlignment = Alignment.End,
        verticalArrangement = Arrangement.spacedBy(10.dp),
      ) {
        if (onToggleFullscreen != null) {
          var fsFocused by remember { mutableStateOf(false) }
          val fsShape = RoundedCornerShape(12.dp)
          Row(
            modifier = Modifier
              .testTag("iptv_fullscreen_button")
              .onFocusChanged { fsFocused = it.isFocused }
              .clip(fsShape)
              .background(if (fsFocused) FocusIvory else Color(0xB3000000))
              .border(1.dp, if (fsFocused) FocusIvory else Outline, fsShape)
              .clickable(
                interactionSource = remember { MutableInteractionSource() },
                indication = null,
                role = Role.Button,
                onClick = { onToggleFullscreen() },
              )
              .padding(horizontal = 18.dp, vertical = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(10.dp),
          ) {
            Text(
              text = if (fullscreen) "\u2715" else "\u26F6",
              color = if (fsFocused) TextInverse else TextPrimary,
              fontSize = 18.sp,
              fontWeight = FontWeight.Bold,
            )
            Text(
              text = if (fullscreen) "EXIT FULLSCREEN" else "FULLSCREEN",
              color = if (fsFocused) TextInverse else TextPrimary,
              fontSize = 14.sp,
              fontWeight = FontWeight.Bold,
              letterSpacing = 1.sp,
              maxLines = 1,
            )
          }
        }
        if (!statusMessage.isNullOrBlank()) {
          Text(
            text = statusMessage,
            color = TextSecondary,
            fontSize = 13.sp,
            maxLines = 2,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier
              .clip(RoundedCornerShape(10.dp))
              .background(Color(0xB3000000))
              .padding(horizontal = 14.dp, vertical = 8.dp)
              .widthIn(max = 420.dp),
          )
        }
      }

      if (!showList) {
        Text(
          text = "OK / Menu: channel list",
          color = TextSecondary,
          fontSize = 13.sp,
          modifier = Modifier
            .align(Alignment.BottomEnd)
            .padding(24.dp)
            .clip(RoundedCornerShape(10.dp))
            .background(Color(0x99000000))
            .padding(horizontal = 14.dp, vertical = 8.dp),
        )
      }

      if (showList) {
        // Scrim over the video; the list panel sits on the leading edge.
        Box(modifier = Modifier.fillMaxSize().background(Color(0x73000000)))
        ChannelListPanel(
          rows = rows,
          totalChannels = sourceChannels.size,
          favouritesCount = favourites.size,
          sources = sources,
          sourceFilter = sourceFilter,
          onSourceChange = { sourceFilter = it },
          epg = epg,
          nowMs = nowMs,
          onRefresh = onRefresh,
          filter = filter,
          selectedId = selected?.id,
          focusRequestId = focusRequestId,
          targetFocus = targetFocus,
          onFocusRequestHandled = { focusRequestId = null },
          listState = listState,
          onFilterChange = { filter = it },
          onSelect = { channel ->
            showList = false
            recents = (listOf(channel.id) + recents).distinct().take(IptvLocalStore.MAX_RECENTS)
            if (channel.id == selected?.id) {
              // Re-selecting the current channel retries playback (useful after an error).
              attempt++
            } else {
              onSelectChannel(channel)
            }
          },
          onToggleFavourite = { channel ->
            val removing = channel.id in favouriteIds
            if (removing && filter == ChannelFilter.FAVOURITES) {
              val itemRows = rows.filterIsInstance<ChannelRow.Item>()
              val removedIndex = itemRows.indexOfFirst { it.channel.id == channel.id }
              val remaining = itemRows.filter { it.channel.id != channel.id }
              val next = remaining.getOrNull(removedIndex.coerceIn(0, (remaining.size - 1).coerceAtLeast(0)))
              favourites = favourites - channel.id
              if (next != null) {
                refocusChannelId = next.channel.id
              } else {
                // No favourites left: fall back to the full list and keep focus on this channel.
                filter = ChannelFilter.ALL
                refocusChannelId = channel.id
              }
            } else {
              favourites = if (removing) favourites - channel.id else favourites + channel.id
            }
          },
          modifier = Modifier.align(Alignment.CenterStart),
        )
      }
    } else {
      EmptyState(
        isConfigured = isConfigured,
        isLoading = isLoading,
        statusMessage = statusMessage,
        onOpenSettings = onOpenSettings,
        actionFocus = actionFocus,
      )
    }
  }
}

// ---------------------------------------------------------------------------------------------
// Player
// ---------------------------------------------------------------------------------------------

@Composable
private fun IptvPlayerPane(
  channel: IptvChannel,
  attempt: Int,
  modifier: Modifier = Modifier,
) {
  val context = LocalContext.current
  // Created only while this composable is in composition; released when the IPTV tab leaves.
  // Use the same VLC-style UA as the playlist fetch (many IPTV CDNs reject ExoPlayer's default
  // UA), allow cross-protocol redirects (http m3u8 -> https segments and vice versa) and set
  // TV-friendly timeouts.
  val httpFactory = remember {
    DefaultHttpDataSource.Factory()
      .setUserAgent(IptvPlaylistLoader.USER_AGENT)
      .setConnectTimeoutMs(IptvPlaylistLoader.CONNECT_TIMEOUT_MS)
      .setReadTimeoutMs(IptvPlaylistLoader.READ_TIMEOUT_MS)
      .setAllowCrossProtocolRedirects(true)
  }
  val player = remember {
    ExoPlayer.Builder(context)
      .setMediaSourceFactory(DefaultMediaSourceFactory(httpFactory))
      .build()
  }
  var errorMessage by remember(channel.id, attempt) { mutableStateOf<String?>(null) }
  var buffering by remember(channel.id, attempt) { mutableStateOf(true) }
  var resumeAfterStop by remember { mutableStateOf(false) }
  var probedStreamError by remember(channel.id, attempt) { mutableStateOf(false) }

  // When the self-hosted service answers a channel URL with a JSON/plain-text notice
  // (copyright restriction, batch-probing pause, ...), show that message instead of a
  // generic player error. Runs once per failed attempt and only for the selected channel.
  LaunchedEffect(errorMessage, channel.id, attempt) {
    if (errorMessage != null && !probedStreamError) {
      probedStreamError = true
      val serverMessage = withContext(Dispatchers.IO) {
        IptvPlaylistLoader.probeStreamError(channel.streamUrl)
      }
      if (serverMessage != null && errorMessage != null) {
        errorMessage = serverMessage
      }
    }
  }

  DisposableEffect(player) {
    onDispose { player.release() }
  }

  // Attach listener and (re)load the selected stream (also on manual retry via attempt).
  DisposableEffect(player, channel.id, channel.streamUrl, attempt) {
    errorMessage = null
    buffering = true
    val listener = object : Player.Listener {
      override fun onPlayerError(error: PlaybackException) {
        android.util.Log.i("SpeedTV", "iptv player error: ${error.errorCodeName} ${error.message} channel=${channel.name}")
        errorMessage = describePlaybackError(error)
        buffering = false
      }

      override fun onPlaybackStateChanged(playbackState: Int) {
        android.util.Log.i("SpeedTV", "iptv playbackState=$playbackState channel=${channel.name}")
        buffering = playbackState == Player.STATE_BUFFERING
      }

      override fun onIsPlayingChanged(isPlaying: Boolean) {
        android.util.Log.i("SpeedTV", "iptv isPlaying=$isPlaying channel=${channel.name}")
        if (isPlaying) errorMessage = null
      }
    }
    player.addListener(listener)
    if (IptvPlaylistLoader.isHlsStreamUrl(channel.streamUrl)) {
      // Force HlsMediaSource for m3u8 and for extension-less server endpoints (short-id URLs
      // that 302 to an HLS stream); progressive mp4/mp3 channels keep the default source.
      val mediaSource = HlsMediaSource.Factory(DefaultDataSource.Factory(context, httpFactory))
        .setAllowChunklessPreparation(true)
        .createMediaSource(mediaItemFor(channel.streamUrl))
      player.setMediaSource(mediaSource)
    } else {
      player.setMediaItem(mediaItemFor(channel.streamUrl))
    }
    player.prepare()
    player.playWhenReady = true
    onDispose {
      player.removeListener(listener)
      player.stop()
      player.clearMediaItems()
    }
  }

  // Pause while the host activity is stopped (screen off / another app) and resume on return.
  val lifecycleOwner = LocalLifecycleOwner.current
  DisposableEffect(lifecycleOwner, player) {
    val observer = LifecycleEventObserver { _, event ->
      when (event) {
        Lifecycle.Event.ON_STOP -> {
          if (player.playWhenReady) {
            resumeAfterStop = true
            player.pause()
          }
        }
        Lifecycle.Event.ON_START -> {
          if (resumeAfterStop) {
            resumeAfterStop = false
            if (player.playerError == null) player.play()
          }
        }
        else -> Unit
      }
    }
    lifecycleOwner.lifecycle.addObserver(observer)
    onDispose { lifecycleOwner.lifecycle.removeObserver(observer) }
  }

  Box(modifier = modifier.background(Color.Black)) {
    AndroidView(
      factory = { ctx ->
        PlayerView(ctx).also { view ->
          view.useController = false
          view.setShowBuffering(PlayerView.SHOW_BUFFERING_NEVER)
          view.setShutterBackgroundColor(android.graphics.Color.BLACK)
          view.resizeMode = AspectRatioFrameLayout.RESIZE_MODE_FIT
          view.keepScreenOn = true
          view.layoutParams = ViewGroup.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT,
            ViewGroup.LayoutParams.MATCH_PARENT,
          )
          view.player = player
        }
      },
      update = { view ->
        view.player = player
        view.keepScreenOn = true
      },
      modifier = Modifier.fillMaxSize(),
    )

    val error = errorMessage
    if (error != null) {
      Box(
        modifier = Modifier.fillMaxSize().background(Color(0xCC000000)),
        contentAlignment = Alignment.Center,
      ) {
        Column(
          horizontalAlignment = Alignment.CenterHorizontally,
          verticalArrangement = Arrangement.spacedBy(12.dp),
          modifier = Modifier
            .padding(40.dp)
            .widthIn(max = 720.dp)
            .clip(RoundedCornerShape(16.dp))
            .background(RaisedSurface)
            .padding(horizontal = 32.dp, vertical = 26.dp),
        ) {
          Text(
            text = channel.name,
            color = TextSecondary,
            fontSize = 14.sp,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
          )
          Text(
            text = "Playback failed",
            color = TextPrimary,
            fontSize = 26.sp,
            fontWeight = FontWeight.SemiBold,
          )
          Text(
            text = error,
            color = TextSecondary,
            fontSize = 16.sp,
            textAlign = TextAlign.Center,
          )
          Text(
            text = "Press OK or Menu to choose another channel.",
            color = TextMuted,
            fontSize = 14.sp,
            textAlign = TextAlign.Center,
          )
        }
      }
    } else if (buffering) {
      Row(
        modifier = Modifier
          .align(Alignment.BottomStart)
          .padding(24.dp)
          .clip(RoundedCornerShape(10.dp))
          .background(Color(0xB3000000))
          .padding(horizontal = 14.dp, vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
      ) {
        CircularProgressIndicator(
          color = SpeedRed,
          strokeWidth = 2.dp,
          modifier = Modifier.size(16.dp),
        )
        Text(text = "Connecting to stream\u2026", color = TextPrimary, fontSize = 13.sp)
      }
    }
  }
}

/**
 * Builds the MediaItem. URLs that mention m3u8 are pinned to the HLS MIME type so extension-less
 * HLS endpoints (e.g. ".../live/user/pass/123?output=m3u8") are not mistaken for progressive media.
 */
private fun mediaItemFor(streamUrl: String): MediaItem {
  val builder = MediaItem.Builder().setUri(streamUrl)
  if (IptvPlaylistLoader.isHlsStreamUrl(streamUrl)) {
    builder.setMimeType(MimeTypes.APPLICATION_M3U8)
  }
  return builder.build()
}

private fun describePlaybackError(error: PlaybackException): String {
  val reason = when (error.errorCode) {
    PlaybackException.ERROR_CODE_IO_NETWORK_CONNECTION_FAILED,
    PlaybackException.ERROR_CODE_IO_NETWORK_CONNECTION_TIMEOUT -> "Network unavailable or stream server not responding."
    PlaybackException.ERROR_CODE_IO_BAD_HTTP_STATUS -> "Stream server rejected the request (${error.errorCodeName})."
    PlaybackException.ERROR_CODE_IO_FILE_NOT_FOUND -> "Stream not found (404)."
    PlaybackException.ERROR_CODE_IO_CLEARTEXT_NOT_PERMITTED -> "Insecure HTTP stream is blocked by the app's network security policy."
    PlaybackException.ERROR_CODE_IO_UNSPECIFIED,
    PlaybackException.ERROR_CODE_IO_READ_POSITION_OUT_OF_RANGE -> "Could not read the stream."
    PlaybackException.ERROR_CODE_PARSING_CONTAINER_MALFORMED,
    PlaybackException.ERROR_CODE_PARSING_MANIFEST_MALFORMED,
    PlaybackException.ERROR_CODE_PARSING_CONTAINER_UNSUPPORTED,
    PlaybackException.ERROR_CODE_PARSING_MANIFEST_UNSUPPORTED -> "Unsupported or broken stream format (this player supports HLS/m3u8 and progressive streams)."
    PlaybackException.ERROR_CODE_DECODER_INIT_FAILED,
    PlaybackException.ERROR_CODE_DECODER_QUERY_FAILED,
    PlaybackException.ERROR_CODE_DECODING_FAILED,
    PlaybackException.ERROR_CODE_DECODING_FORMAT_EXCEEDS_CAPABILITIES,
    PlaybackException.ERROR_CODE_DECODING_FORMAT_UNSUPPORTED -> "This stream's audio/video codec is not supported on this device."
    PlaybackException.ERROR_CODE_BEHIND_LIVE_WINDOW -> "Stream fell behind the live window. Try again."
    else -> error.errorCodeName
  }
  return reason
}

// ---------------------------------------------------------------------------------------------
// Empty / unconfigured state
// ---------------------------------------------------------------------------------------------

@Composable
private fun EmptyState(
  isConfigured: Boolean,
  isLoading: Boolean,
  statusMessage: String?,
  onOpenSettings: () -> Unit,
  actionFocus: FocusRequester,
) {
  Box(
    modifier = Modifier.fillMaxSize(),
    contentAlignment = Alignment.Center,
  ) {
    Column(
      horizontalAlignment = Alignment.CenterHorizontally,
      verticalArrangement = Arrangement.spacedBy(18.dp),
      modifier = Modifier.padding(48.dp).widthIn(max = 760.dp),
    ) {
      Text(
        text = "LIVE TV",
        color = TextMuted,
        fontSize = 14.sp,
        letterSpacing = 4.sp,
        fontWeight = FontWeight.SemiBold,
      )
      when {
        !isConfigured -> {
          Text(
            text = "Add IPTV playlist in Settings",
            color = TextPrimary,
            fontSize = 28.sp,
            fontWeight = FontWeight.SemiBold,
            textAlign = TextAlign.Center,
          )
          Text(
            text = "Paste an M3U / M3U8 playlist URL (or Xtream credentials) in Settings to watch live channels here.",
            color = TextSecondary,
            fontSize = 16.sp,
            textAlign = TextAlign.Center,
          )
        }
        isLoading -> {
          CircularProgressIndicator(color = SpeedRed, strokeWidth = 3.dp, modifier = Modifier.size(36.dp))
          Text(
            text = statusMessage?.takeIf { it.isNotBlank() } ?: "Loading playlist\u2026",
            color = TextPrimary,
            fontSize = 24.sp,
            fontWeight = FontWeight.SemiBold,
            textAlign = TextAlign.Center,
          )
        }
        else -> {
          Text(
            text = statusMessage?.takeIf { it.isNotBlank() } ?: "No channels in playlist",
            color = TextPrimary,
            fontSize = 26.sp,
            fontWeight = FontWeight.SemiBold,
            textAlign = TextAlign.Center,
          )
          Text(
            text = "Open Settings to check the playlist URL or try again later.",
            color = TextSecondary,
            fontSize = 16.sp,
            textAlign = TextAlign.Center,
          )
        }
      }
      ActionButton(
        text = "Open Settings",
        onClick = onOpenSettings,
        modifier = Modifier.focusRequester(actionFocus),
      )
    }
  }
}

// ---------------------------------------------------------------------------------------------
// Channel list
// ---------------------------------------------------------------------------------------------

private enum class ChannelFilter(val label: String) {
  ALL("All"),
  FAVOURITES("Favourites"),
  RECENT("\u6700\u8fd1"),
  CHINESE("\u4e2d\u6587"),
}

private sealed interface ChannelRow {
  data class Header(val group: String, val count: Int) : ChannelRow
  data class Item(val channel: IptvChannel, val favourite: Boolean) : ChannelRow
}

private fun isChineseChannel(channel: IptvChannel): Boolean =
  channel.name.any { it in '\u4e00'..'\u9fff' } || channel.group.any { it in '\u4e00'..'\u9fff' }

/** Filters, then groups by group title (first-seen group order, playlist order inside a group). */
private fun buildChannelRows(
  channels: List<IptvChannel>,
  filter: ChannelFilter,
  favourites: Set<String>,
  recents: List<String> = emptyList(),
): List<ChannelRow> {
  val filtered = when (filter) {
    ChannelFilter.ALL -> channels
    ChannelFilter.FAVOURITES -> channels.filter { it.id in favourites }
    ChannelFilter.RECENT -> recents.mapNotNull { id -> channels.firstOrNull { it.id == id } }
    ChannelFilter.CHINESE -> channels.filter(::isChineseChannel)
  }
  val grouped = LinkedHashMap<String, MutableList<IptvChannel>>()
  for (channel in filtered) {
    val group = channel.group.ifBlank { M3uParser.UNGROUPED }
    grouped.getOrPut(group) { ArrayList() }.add(channel)
  }
  val rows = ArrayList<ChannelRow>(filtered.size + grouped.size)
  for ((group, members) in grouped) {
    rows += ChannelRow.Header(group, members.size)
    for (channel in members) rows += ChannelRow.Item(channel, channel.id in favourites)
  }
  return rows
}

@Composable
private fun ChannelListPanel(
  rows: List<ChannelRow>,
  totalChannels: Int,
  favouritesCount: Int,
  sources: List<String>,
  sourceFilter: String?,
  onSourceChange: (String?) -> Unit,
  epg: EpgGuide?,
  nowMs: Long,
  onRefresh: (() -> Unit)?,
  filter: ChannelFilter,
  selectedId: String?,
  focusRequestId: String?,
  targetFocus: FocusRequester,
  onFocusRequestHandled: () -> Unit,
  listState: LazyListState,
  onFilterChange: (ChannelFilter) -> Unit,
  onSelect: (IptvChannel) -> Unit,
  onToggleFavourite: (IptvChannel) -> Unit,
  modifier: Modifier = Modifier,
) {
  Column(
    modifier = modifier
      .fillMaxHeight()
      .width(460.dp)
      .background(Color(0xF20A0C0C))
      .padding(top = 26.dp, bottom = 16.dp),
  ) {
    Row(
      modifier = Modifier.fillMaxWidth().padding(horizontal = 24.dp),
      verticalAlignment = Alignment.CenterVertically,
      horizontalArrangement = Arrangement.SpaceBetween,
    ) {
      Text(text = "Live TV", color = TextPrimary, fontSize = 24.sp, fontWeight = FontWeight.Bold)
      Text(text = "$totalChannels channels", color = TextMuted, fontSize = 13.sp)
    }

    Row(
      modifier = Modifier
        .fillMaxWidth()
        .horizontalScroll(rememberScrollState())
        .padding(horizontal = 24.dp, vertical = 14.dp),
      horizontalArrangement = Arrangement.spacedBy(10.dp),
      verticalAlignment = Alignment.CenterVertically,
    ) {
      for (option in ChannelFilter.entries) {
        FilterChip(
          label = if (option == ChannelFilter.FAVOURITES && favouritesCount > 0) "${option.label} ($favouritesCount)" else option.label,
          selected = filter == option,
          onClick = { onFilterChange(option) },
        )
      }
      if (onRefresh != null) {
        FilterChip(label = "\u21bb REFRESH", selected = false, onClick = onRefresh)
      }
    }

    // Playlist/source row: only shown when more than one playlist link is loaded, so
    // channels from every configured source are directly reachable.
    if (sources.size > 1) {
      Row(
        modifier = Modifier
          .fillMaxWidth()
          .horizontalScroll(rememberScrollState())
          .padding(horizontal = 24.dp)
          .padding(bottom = 12.dp),
        horizontalArrangement = Arrangement.spacedBy(10.dp),
        verticalAlignment = Alignment.CenterVertically,
      ) {
        FilterChip(
          label = "ALL SOURCES ($totalChannels)",
          selected = sourceFilter == null,
          onClick = { onSourceChange(null) },
        )
        for (source in sources) {
          FilterChip(
            label = source,
            selected = sourceFilter == source,
            onClick = { onSourceChange(source) },
          )
        }
      }
    }

    LazyColumn(
      state = listState,
      modifier = Modifier.fillMaxSize(),
      contentPadding = PaddingValues(horizontal = 16.dp, vertical = 4.dp),
      verticalArrangement = Arrangement.spacedBy(4.dp),
    ) {
      if (rows.isEmpty()) {
        item(key = "empty") {
          val message = when (filter) {
            ChannelFilter.FAVOURITES -> "No favourites yet. Press Menu on a channel to add it."
            ChannelFilter.RECENT -> "No recently watched channels yet."
            ChannelFilter.CHINESE -> "No Chinese-language channels in this playlist."
            ChannelFilter.ALL -> "No channels in playlist"
          }
          Text(
            text = message,
            color = TextSecondary,
            fontSize = 15.sp,
            modifier = Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 24.dp),
          )
        }
      }
      rows.forEach { row ->
        when (row) {
          is ChannelRow.Header -> item(key = "h:${row.group}") { GroupHeader(group = row.group, count = row.count) }
          is ChannelRow.Item -> item(key = "c:${row.channel.id}") {
            val requestFocus = row.channel.id == focusRequestId
            ChannelItemRow(
              channel = row.channel,
              isFavourite = row.favourite,
              isCurrent = row.channel.id == selectedId,
              epg = epg,
              nowMs = nowMs,
              focusRequester = if (requestFocus) targetFocus else null,
              onFocused = { if (requestFocus) onFocusRequestHandled() },
              onSelect = { onSelect(row.channel) },
              onToggleFavourite = { onToggleFavourite(row.channel) },
            )
          }
        }
      }
    }

    Text(
      text = "OK: watch   Menu: favourite   Back: close",
      color = TextSubtle,
      fontSize = 12.sp,
      modifier = Modifier.padding(horizontal = 24.dp, vertical = 10.dp),
    )
  }
}

@Composable
private fun GroupHeader(group: String, count: Int) {
  Row(
    modifier = Modifier.fillMaxWidth().padding(start = 12.dp, end = 12.dp, top = 14.dp, bottom = 4.dp),
    verticalAlignment = Alignment.CenterVertically,
    horizontalArrangement = Arrangement.SpaceBetween,
  ) {
    Text(
      text = group.uppercase(),
      color = TextMuted,
      fontSize = 12.sp,
      letterSpacing = 1.4.sp,
      fontWeight = FontWeight.SemiBold,
      maxLines = 1,
      overflow = TextOverflow.Ellipsis,
      modifier = Modifier.weight(1f),
    )
    Text(text = count.toString(), color = TextSubtle, fontSize = 12.sp, modifier = Modifier.padding(start = 8.dp))
  }
}

@Composable
private fun ChannelItemRow(
  channel: IptvChannel,
  isFavourite: Boolean,
  isCurrent: Boolean,
  epg: EpgGuide?,
  nowMs: Long,
  focusRequester: FocusRequester?,
  onFocused: () -> Unit,
  onSelect: () -> Unit,
  onToggleFavourite: () -> Unit,
) {
  var focused by remember { mutableStateOf(false) }
  val shape = RoundedCornerShape(8.dp)
  val base = if (focusRequester != null) Modifier.focusRequester(focusRequester) else Modifier

  Row(
    modifier = base
      .fillMaxWidth()
      .onFocusChanged {
        focused = it.isFocused
        if (it.isFocused) onFocused()
      }
      .clip(shape)
      .background(
        when {
          focused -> FocusIvory
          isCurrent -> Color(0xFF1D2323)
          else -> Color.Transparent
        },
      )
      .clickable(onClick = onSelect)
      .onPreviewKeyEvent { event ->
        if (event.type == KeyEventType.KeyDown && event.key == Key.Menu) {
          onToggleFavourite()
          true
        } else {
          false
        }
      }
      .padding(horizontal = 12.dp, vertical = 11.dp),
    verticalAlignment = Alignment.CenterVertically,
    horizontalArrangement = Arrangement.spacedBy(10.dp),
  ) {
    Box(
      modifier = Modifier
        .size(7.dp)
        .clip(CircleShape)
        .background(
          when {
            isCurrent -> SpeedRed
            focused -> TextInverse.copy(alpha = 0.35f)
            else -> Color(0x33FFFFFF)
          },
        ),
    )
    Column(modifier = Modifier.weight(1f)) {
      Text(
        text = channel.name,
        color = if (focused) TextInverse else TextPrimary,
        fontSize = 16.sp,
        fontWeight = if (focused || isCurrent) FontWeight.SemiBold else FontWeight.Normal,
        maxLines = 1,
        overflow = TextOverflow.Ellipsis,
      )
      if (channel.group.isNotBlank() && channel.group != M3uParser.UNGROUPED) {
        Text(
          text = channel.group,
          color = if (focused) TextInverse.copy(alpha = 0.65f) else TextMuted,
          fontSize = 11.sp,
          maxLines = 1,
          overflow = TextOverflow.Ellipsis,
        )
      }
      val current = epg?.current(channel, nowMs)
      if (current != null) {
        Text(
          text = "${current.title}  ${epgTimeRange(current)}",
          color = if (focused) TextInverse.copy(alpha = 0.85f) else TextSecondary,
          fontSize = 11.sp,
          maxLines = 1,
          overflow = TextOverflow.Ellipsis,
        )
      }
    }
    if (isFavourite) {
      Text(
        text = "\u2605",
        color = if (focused) TextInverse else Color(0xFFE8C15A),
        fontSize = 16.sp,
      )
    }
  }
}

private fun epgTimeRange(programme: EpgProgramme): String {
  val format = java.text.SimpleDateFormat("HH:mm", java.util.Locale.US)
  return "${format.format(java.util.Date(programme.startMs))}-${format.format(java.util.Date(programme.stopMs))}"
}

@Composable
private fun FilterChip(
  label: String,
  selected: Boolean,
  onClick: () -> Unit,
) {
  var focused by remember { mutableStateOf(false) }
  val shape = RoundedCornerShape(50)
  Box(
    modifier = Modifier
      .onFocusChanged { focused = it.isFocused }
      .clip(shape)
      .background(
        when {
          selected -> FocusIvory
          focused -> RaisedSurface
          else -> Color(0xFF161A1A)
        },
      )
      .border(
        BorderStroke(1.dp, if (focused || selected) FocusIvory else Outline),
        shape,
      )
      .clickable(onClick = onClick)
      .padding(horizontal = 16.dp, vertical = 8.dp),
    contentAlignment = Alignment.Center,
  ) {
    Text(
      text = label,
      color = if (selected) TextInverse else if (focused) TextPrimary else TextSecondary,
      fontSize = 14.sp,
      fontWeight = if (selected || focused) FontWeight.SemiBold else FontWeight.Normal,
      maxLines = 1,
    )
  }
}

@Composable
private fun ActionButton(
  text: String,
  onClick: () -> Unit,
  modifier: Modifier = Modifier,
) {
  var focused by remember { mutableStateOf(false) }
  val shape = RoundedCornerShape(10.dp)
  Box(
    modifier = modifier
      .onFocusChanged { focused = it.isFocused }
      .clip(shape)
      .background(if (focused) FocusIvory else RaisedSurface)
      .border(BorderStroke(1.dp, if (focused) FocusIvory else Outline), shape)
      .clickable(onClick = onClick)
      .padding(horizontal = 28.dp, vertical = 14.dp),
    contentAlignment = Alignment.Center,
  ) {
    Text(
      text = text,
      color = if (focused) TextInverse else TextPrimary,
      fontSize = 17.sp,
      fontWeight = FontWeight.SemiBold,
    )
  }
}
