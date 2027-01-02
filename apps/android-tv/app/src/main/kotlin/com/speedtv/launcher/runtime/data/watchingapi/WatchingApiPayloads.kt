package com.speedtv.launcher.runtime.data.watchingapi

import com.speedtv.launcher.runtime.domain.model.MediaItem
import com.speedtv.launcher.runtime.domain.model.MediaKind
import com.speedtv.launcher.runtime.domain.model.WatchNextType
import java.security.MessageDigest
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import java.util.TimeZone

/**
 * Relay TV Watching API (v1) — pure Kotlin payload/query helpers shared by the local HTTP
 * server and JVM unit tests. No Android APIs are touched here.
 *
 * See docs/launcher-watching-api.md in the Relay TV repository for the contract.
 */
object WatchingApi {
  const val HOST = "127.0.0.1"
  const val PORT = 8787
  const val SERVICE_NAME = "relay-tv-watching"
  const val API_VERSION = 1
  const val SCHEMA_VERSION = 1
  const val DEFAULT_LIMIT = 20
  const val MAX_LIMIT = 50
  const val SECTION_CONTINUE = "continue-watching"
  const val SECTION_RECOMMENDED = "recommended"
  const val TITLE_CONTINUE = "Continue watching"
  const val TITLE_RECOMMENDED = "Recommended"
  const val ASSET_PATH_PREFIX = "/v1/assets/"
  const val ASSET_URL_PREFIX = "/v1/assets/"
  const val D1_EXECUTE_PATH = "/d1/execute"
  const val TOKEN_HEADER = "authorization"

  /** Preferred device settings keys; both are written from `am start` extras, never hardcoded. */
  const val SETTING_TOKEN = "watching_api_token"
  const val SETTING_HOST = "watching_api_host"

  /** True for listen hosts that are only reachable on the device itself. */
  fun isLoopbackHost(host: String): Boolean {
    val value = host.trim().lowercase(Locale.US)
    return value == "localhost" || value == "::1" || value == "[::1]" || value.startsWith("127.")
  }

  /** Asset paths are restricted to a content hash + safe image extension (no slashes or dots). */
  val ASSET_KEY_REGEX = Regex("^[a-f0-9]{16,64}\\.(jpg|jpeg|png|webp)$")

  private val PACKAGE_PROVIDER_LABELS = mapOf(
    "com.netflix.ninja" to "Netflix",
    "com.amazon.amazonvideo.livingroom" to "Prime Video",
    "com.amazon.avod.thirdpartyclient" to "Prime Video",
    "com.amazon.firebat" to "Prime Video",
    "com.google.android.youtube.tv" to "YouTube",
    "com.google.android.youtube" to "YouTube",
    "com.google.android.youtube.tvkids" to "YouTube Kids",
    "com.haystack.android" to "Haystack News",
    "com.disney.disneyplus" to "Disney+",
    "com.bilibili.tv" to "Bilibili",
    "tv.danmaku.bili" to "Bilibili",
    "com.peacocktv.peacockandroid" to "Peacock",
    "com.hulu.livingroom.app" to "Hulu",
    "com.hbo.hbonow" to "HBO Max",
    "com.wbd.stream" to "Max",
    "com.plexapp.android" to "Plex",
    "org.chromium.youtube" to "YouTube",
  )

  internal val PACKAGE_SOURCE_SLUGS = mapOf(
    "com.netflix.ninja" to "netflix",
    "com.amazon.amazonvideo.livingroom" to "primevideo",
    "com.amazon.avod.thirdpartyclient" to "primevideo",
    "com.amazon.firebat" to "primevideo",
    "com.google.android.youtube.tv" to "youtube",
    "com.google.android.youtube" to "youtube",
    "com.google.android.youtube.tvkids" to "youtubekids",
    "com.haystack.android" to "haystack",
    "com.disney.disneyplus" to "disneyplus",
    "com.bilibili.tv" to "bilibili",
    "tv.danmaku.bili" to "bilibili",
    "com.peacocktv.peacockandroid" to "peacock",
    "com.hulu.livingroom.app" to "hulu",
    "com.hbo.hbonow" to "hbomax",
    "com.wbd.stream" to "max",
    "com.plexapp.android" to "plex",
  )

  /**
   * Default provider label: known package map, human-readable MediaItem.source,
   * or a cleaned-up package segment. The Android server can override this with
   * PackageManager application labels for unknown packages.
   */
  fun defaultProviderLabel(item: MediaItem): String {
    val pkg = item.sourcePackageName?.trim().orEmpty()
    PACKAGE_PROVIDER_LABELS[pkg]?.let { return it }
    val source = item.source.trim()
    if (source.isNotEmpty() && !looksLikePackage(source)) return source
    if (source.isNotEmpty()) return source
    return "TV provider"
  }

  fun baseUrl(port: Int = PORT): String = "http://$HOST:$port"
}

/**
 * Base URL that `/v1/assets/...` links inside a payload must use. The server always binds
 * 127.0.0.1:8787 on the device, but clients reach it through adb forwards on other local
 * ports (the GPUI shell maps an emulator to 8788), so the listen address alone would point
 * artwork at a port nothing is listening on. Prefer the request's Host header (which names
 * the endpoint the client actually used) and fall back to the listen address when it is
 * missing or malformed.
 */
fun assetBaseUrlFor(hostHeader: String?, port: Int = WatchingApi.PORT): String {
  val host = hostHeader?.trim().orEmpty()
  if (host.isEmpty() || host.any { it.isWhitespace() } || host.contains('/') || host.contains('@')) {
    return WatchingApi.baseUrl(port)
  }
  return "http://$host"
}

/** Snapshot served by the launcher; [ready] is false until real Watching data has loaded. */
data class WatchingApiSnapshot(
  val ready: Boolean = false,
  val continueWatching: List<MediaItem> = emptyList(),
  val recommendations: List<MediaItem> = emptyList(),
)

data class WatchingPayload(
  val json: String,
  val revision: String,
)

/** Query error mapped by the HTTP server to a 400 JSON error. */
class WatchingQueryException(val code: String, message: String) : Exception(message)

/** ISO 8601 UTC timestamp with second precision, e.g. 2026-12-31T08:00:00Z. */
fun isoUtc(millis: Long): String {
  val format = SimpleDateFormat("yyyy-MM-dd'T'HH:mm:ss'Z'", Locale.US)
  format.timeZone = TimeZone.getTimeZone("UTC")
  return format.format(Date(millis))
}

internal fun looksLikePackage(value: String): Boolean {
  val trimmed = value.trim()
  return trimmed.contains('.') && trimmed.none { it.isWhitespace() } && trimmed.count { it == '.' } >= 2
}

/** True for artwork URIs the launcher can proxy through /v1/assets (http(s) or content://). */
fun isFetchableArtwork(uri: String?): Boolean {
  val value = uri?.trim().orEmpty()
  return value.startsWith("http://", ignoreCase = true) ||
    value.startsWith("https://", ignoreCase = true) ||
    value.startsWith("content://", ignoreCase = true)
}

/** Stable asset key derived from the source URI: 24 hex chars + image extension. */
fun assetKeyForUri(uri: String): String {
  val digest = MessageDigest.getInstance("SHA-256").digest(uri.toByteArray(Charsets.UTF_8))
  val hex = digest.toHex().substring(0, 24)
  val path = uri.substringBefore('?').substringBefore('#').lowercase(Locale.US)
  val ext = when {
    path.endsWith(".png") -> "png"
    path.endsWith(".webp") -> "webp"
    else -> "jpg"
  }
  return "$hex.$ext"
}

fun assetUrlFor(uri: String?, baseUrl: String = WatchingApi.baseUrl()): String? {
  if (!isFetchableArtwork(uri)) return null
  return "${baseUrl.trimEnd('/')}${WatchingApi.ASSET_URL_PREFIX}${assetKeyForUri(uri!!)}"
}

/** Parses `limit` (default 20, clamped to 1..50). Non-numeric / non-positive throws. */
fun parseWatchingLimit(raw: String?): Int {
  val text = raw?.trim().orEmpty()
  if (text.isEmpty()) return WatchingApi.DEFAULT_LIMIT
  val parsed = text.toIntOrNull()
    ?: throw WatchingQueryException("INVALID_LIMIT", "limit must be an integer")
  if (parsed <= 0) throw WatchingQueryException("INVALID_LIMIT", "limit must be greater than 0")
  return parsed.coerceAtMost(WatchingApi.MAX_LIMIT)
}

/** Encodes the Recommended offset as base64 of `{"offset":N}` (example: eyJvZmZzZXQiOjIwfQ==). */
fun encodeWatchingCursor(offset: Int): String {
  require(offset >= 0) { "offset must be >= 0" }
  return base64Encode("{\"offset\":$offset}".toByteArray(Charsets.UTF_8))
}

/** Decodes a cursor; blank returns 0. Throws [WatchingQueryException] for malformed input. */
fun decodeWatchingCursor(raw: String?): Int {
  val text = raw?.trim().orEmpty()
  if (text.isEmpty()) return 0
  val decoded = base64Decode(text)
    ?: throw WatchingQueryException("INVALID_CURSOR", "cursor is not valid base64")
  // Parse with the dependency-free JSON reader instead of a regex: Android's ICU regex
  // engine rejects a lone '}' that JVM Pattern accepts (this caused a 500 on Android).
  val root = try {
    com.speedtv.launcher.runtime.data.trending.TmdbJson.parseObject(String(decoded, Charsets.UTF_8))
  } catch (_: Exception) {
    throw WatchingQueryException("INVALID_CURSOR", "cursor payload is not {\"offset\":N}")
  }
  if (root.keys != setOf("offset")) {
    throw WatchingQueryException("INVALID_CURSOR", "cursor payload is not {\"offset\":N}")
  }
  val number = root["offset"] as? Number
    ?: throw WatchingQueryException("INVALID_CURSOR", "cursor payload is not {\"offset\":N}")
  val value = number.toDouble()
  if (!value.isFinite() || value < 0.0 || value > Int.MAX_VALUE.toDouble() || value != Math.floor(value)) {
    throw WatchingQueryException("INVALID_CURSOR", "cursor offset must be a non-negative integer")
  }
  return value.toInt()
}

fun watchingErrorJson(code: String, message: String): String =
  "{\"error\":{\"code\":${jsonString(code)},\"message\":${jsonString(message)}}}"

fun watchingHealthJson(launcherVersion: String, nowMs: Long): String =
  "{\"ok\":true,\"service\":${jsonString(WatchingApi.SERVICE_NAME)}," +
    "\"version\":${WatchingApi.API_VERSION},\"launcherVersion\":${jsonString(launcherVersion)}," +
    "\"serverTime\":${jsonString(isoUtc(nowMs))}}"

/**
 * Builds the `/v1/watching` JSON document in final display order. Continue watching is
 * always the first `limit` items (cursor ignored); Recommended pages with [cursor].
 */
fun buildWatchingPayload(
  snapshot: WatchingApiSnapshot,
  limit: Int,
  cursor: String?,
  nowMs: Long,
  providerLabel: (MediaItem) -> String = { item -> WatchingApi.defaultProviderLabel(item) },
  assetBaseUrl: String = WatchingApi.baseUrl(),
): WatchingPayload {
  val safeLimit = limit.coerceIn(1, WatchingApi.MAX_LIMIT)
  val recommendedOffset = decodeWatchingCursor(cursor)
  val continueItems = pageWithIds(snapshot.continueWatching.take(safeLimit), providerLabel)
  val recommendedPage = snapshot.recommendations.drop(recommendedOffset).take(safeLimit)
  val recommendedItems = pageWithIds(recommendedPage, providerLabel)
  val totalContinue = snapshot.continueWatching.size
  val totalRecommended = snapshot.recommendations.size
  val nextOffset = recommendedOffset + recommendedPage.size
  val nextCursor = if (recommendedPage.isNotEmpty() && nextOffset < totalRecommended) {
    encodeWatchingCursor(nextOffset)
  } else {
    null
  }

  val sb = StringBuilder(4096)
  val generatedAt = isoUtc(nowMs)
  val revision = watchingRevision(snapshot, providerLabel)
  sb.append('{')
  sb.append("\"schemaVersion\":").append(WatchingApi.SCHEMA_VERSION).append(',')
  sb.append("\"revision\":").append(jsonString(revision)).append(',')
  sb.append("\"generatedAt\":").append(jsonString(generatedAt)).append(',')
  sb.append("\"sections\":[")
  sb.append("{\"id\":").append(jsonString(WatchingApi.SECTION_CONTINUE))
    .append(",\"title\":").append(jsonString(WatchingApi.TITLE_CONTINUE))
    .append(",\"total\":").append(totalContinue)
    .append(",\"items\":[")
  continueItems.forEachIndexed { index, item ->
    if (index > 0) sb.append(',')
    sb.append(itemJson(item, providerLabel, nowMs, assetBaseUrl))
  }
  sb.append("]},")
  sb.append("{\"id\":").append(jsonString(WatchingApi.SECTION_RECOMMENDED))
    .append(",\"title\":").append(jsonString(WatchingApi.TITLE_RECOMMENDED))
    .append(",\"total\":").append(totalRecommended)
    .append(",\"items\":[")
  recommendedItems.forEachIndexed { index, item ->
    if (index > 0) sb.append(',')
    sb.append(itemJson(item, providerLabel, nowMs, assetBaseUrl))
  }
  sb.append("]")
  if (nextCursor != null) sb.append(",\"nextCursor\":").append(jsonString(nextCursor))
  sb.append("}")
  sb.append("]}")
  return WatchingPayload(sb.toString(), revision)
}

/** Stable content revision: changes only when the underlying Watching data changes. */
fun watchingRevision(
  snapshot: WatchingApiSnapshot,
  providerLabel: (MediaItem) -> String = { item -> WatchingApi.defaultProviderLabel(item) },
): String {
  val sb = StringBuilder(1024)
  fun appendSection(items: List<MediaItem>) {
    sb.append(items.size).append('\u0001')
    items.forEachIndexed { index, item ->
      val id = contentIdFor(item, providerLabel)
      sb.append(index).append('\u0002').append(id).append('\u0002')
        .append(item.title).append('\u0002')
        .append(providerLabel(item)).append('\u0002')
        .append(normalizedContentType(item)).append('\u0002')
        .append(item.durationMs ?: -1L).append('\u0002')
        .append(item.playbackPositionMs ?: -1L).append('\u0002')
        .append((item.progress * 1000).toInt()).append('\u0002')
        .append(item.lastEngagementTimeMs ?: -1L).append('\u0002')
        .append(item.remaining).append('\u0002')
        .append(item.playbackIntentUri.orEmpty()).append('\u0002')
        .append(item.artworkUri.orEmpty()).append('\u0002')
        .append(item.thumbnailUri.orEmpty()).append('\u0002')
        .append(item.sourcePackageName.orEmpty()).append('\u0003')
    }
  }
  appendSection(snapshot.continueWatching)
  appendSection(snapshot.recommendations)
  val digest = MessageDigest.getInstance("SHA-256").digest(sb.toString().toByteArray(Charsets.UTF_8))
  return digest.toHex().substring(0, 16)
}

private data class IdentifiedItem(
  val id: String,
  val item: MediaItem,
)

/** Assigns stable content IDs to one page; duplicate media inside the same section gets -2/-3. */
private fun pageWithIds(
  items: List<MediaItem>,
  providerLabel: (MediaItem) -> String,
): List<IdentifiedItem> {
  val seen = HashMap<String, Int>()
  return items.map { item ->
    val base = contentIdFor(item, providerLabel)
    val occurrence = (seen[base] ?: 0) + 1
    seen[base] = occurrence
    IdentifiedItem(if (occurrence == 1) base else "$base-$occurrence", item)
  }
}

/** `source:contentType:nativeId`, e.g. `netflix:movie:80234304` (stable across sections). */
fun contentIdFor(
  item: MediaItem,
  providerLabel: (MediaItem) -> String = { item -> WatchingApi.defaultProviderLabel(item) },
): String {
  val slug = sourceSlug(item)
  val contentType = normalizedContentType(item)
  val native = item.internalProviderId?.trim()?.takeIf { it.isNotEmpty() }
    ?: item.contentId?.trim()?.takeIf { it.isNotEmpty() }
    ?: item.id.substringAfterLast(':').takeIf { it.isNotEmpty() }
    ?: "item"
  val safeNative = sanitizeToken(native).take(96).ifEmpty { "item" }
  return "$slug:$contentType:$safeNative"
}

private fun sourceSlug(item: MediaItem): String {
  val pkg = item.sourcePackageName?.trim().orEmpty()
  WatchingApi.PACKAGE_SOURCE_SLUGS[pkg]?.let { return it }
  val base = when {
    pkg.isNotEmpty() && looksLikePackage(pkg) -> pkg.substringAfterLast('.')
    item.source.isNotBlank() && !looksLikePackage(item.source) -> item.source
    item.source.isNotBlank() -> item.source.substringAfterLast('.')
    else -> "tvprovider"
  }
  return sanitizeToken(base).lowercase(Locale.US).take(32).ifEmpty { "tvprovider" }
}

private fun sanitizeToken(value: String): String {
  val sb = StringBuilder(value.length)
  for (ch in value) {
    sb.append(if (ch.isLetterOrDigit() || ch == '_' || ch == '-' || ch == '.') ch else '_')
  }
  return sb.toString()
}

private fun normalizedContentType(item: MediaItem): String {
  val type = item.contentType.trim().lowercase(Locale.US)
  if (type in ALLOWED_TOP_LEVEL) return type
  return if (item.isLive) "live" else "unknown"
}

private val ALLOWED_TOP_LEVEL = setOf(
  "movie", "series", "episode", "live", "video", "app", "game", "unknown",
)

private fun itemJson(
  identified: IdentifiedItem,
  providerLabel: (MediaItem) -> String,
  nowMs: Long,
  assetBaseUrl: String,
): String {
  val item = identified.item
  val isContinue = item.kind == MediaKind.CONTINUE_WATCHING
  val provider = providerLabel(item).trim().ifEmpty { WatchingApi.defaultProviderLabel(item) }
  val contentType = normalizedContentType(item)
  val title = item.title.trim().ifEmpty { "Untitled" }
  val thumbnailSource = item.thumbnailUri?.takeIf { isFetchableArtwork(it) }
    ?: item.artworkUri?.takeIf { isFetchableArtwork(it) }
  val backdropSource = item.artworkUri?.takeIf { isFetchableArtwork(it) }
  val thumbnailUrl = assetUrlFor(thumbnailSource, assetBaseUrl)
  val backdropUrl = assetUrlFor(backdropSource, assetBaseUrl)
  val playbackUri = item.playbackIntentUri?.trim().orEmpty()
  val launchKind = when {
    playbackUri.startsWith("intent:", ignoreCase = true) ||
      playbackUri.contains("#Intent;", ignoreCase = true) -> "intent"
    playbackUri.isNotEmpty() -> "deeplink"
    else -> "app"
  }
  // TvProvider stamps every row with the app that published it, so `sourcePackageName` names the
  // publisher. An intent-URI launch names the app to open; when it does, that app is what the
  // hub's open_intent has to target (and fall back to), so it wins over the publisher.
  val packageName = (if (launchKind == "intent") packageFromIntentUri(playbackUri) else null)
    ?: item.sourcePackageName?.trim()?.takeIf { it.isNotEmpty() }

  val sb = StringBuilder(512)
  sb.append('{')
  sb.append("\"id\":").append(jsonString(identified.id)).append(',')
  sb.append("\"title\":").append(jsonString(title)).append(',')
  sb.append("\"subtitle\":").append(jsonString(subtitleFor(item, provider, isContinue))).append(',')
  sb.append("\"provider\":").append(jsonString(provider)).append(',')
  sb.append("\"contentType\":").append(jsonString(contentType)).append(',')
  sb.append("\"artwork\":{")
  sb.append("\"thumbnail\":").append(jsonString(thumbnailUrl)).append(',')
  sb.append("\"backdrop\":").append(jsonString(backdropUrl)).append(',')
  sb.append("\"poster\":null}")
  sb.append(',')
  if (item.kind == MediaKind.CONTINUE_WATCHING) {
    sb.append("\"progress\":").append(progressJson(item))
  } else {
    sb.append("\"progress\":null")
  }
  sb.append(',')
  sb.append("\"badges\":").append(badgesJson(item)).append(',')
  if (isContinue) {
    val lastWatched = item.lastEngagementTimeMs?.takeIf { it > 0L } ?: nowMs
    sb.append("\"lastWatchedAt\":").append(jsonString(isoUtc(lastWatched))).append(',')
  } else if ((item.lastEngagementTimeMs ?: 0L) > 0L) {
    sb.append("\"lastWatchedAt\":").append(jsonString(isoUtc(item.lastEngagementTimeMs!!))).append(',')
  }
  sb.append("\"launch\":{")
  sb.append("\"kind\":").append(jsonString(launchKind)).append(',')
  sb.append("\"uri\":").append(jsonString(playbackUri)).append(',')
  sb.append("\"package\":").append(jsonString(packageName))
  sb.append('}')
  sb.append('}')
  return sb.toString()
}

private fun subtitleFor(item: MediaItem, provider: String, isContinue: Boolean): String {
  if (isContinue) {
    val remaining = item.remaining.trim()
    if (remaining.isNotEmpty()) return "$provider · $remaining"
    val detail = singleLine(item.detail)
    return if (detail.isNotEmpty()) "$provider · $detail" else provider
  }
  val detail = singleLine(item.detail)
  return if (detail.isNotEmpty()) detail else provider
}

private fun singleLine(value: String): String =
  value.replace(Regex("\\s+"), " ").trim().take(240)

/**
 * Extracts `package=<pkg>` from an intent URI (`intent:#Intent;action=…;package=com.netflix.ninja;end`).
 * Pure Kotlin: the provider readers and the payload builder resolve launch packages the same way.
 */
internal fun packageFromIntentUri(uri: String?): String? {
  if (uri.isNullOrBlank()) return null
  val match = Regex("[?&#;]package=([A-Za-z0-9_.]+)").find(uri) ?: return null
  return match.groupValues[1].takeIf { it.contains('.') }
}

private fun progressJson(item: MediaItem): String {
  val duration = (item.durationMs ?: 0L).coerceAtLeast(0L)
  val position = (item.playbackPositionMs ?: 0L).coerceAtLeast(0L)
  val rawPercent = if (duration > 0L) {
    (position.toDouble() / duration.toDouble()) * 100.0
  } else {
    item.progress.toDouble().coerceIn(0.0, 1.0) * 100.0
  }
  val percent = (Math.round(rawPercent.coerceIn(0.0, 100.0) * 10.0) / 10.0)
  return "{\"positionMs\":$position,\"durationMs\":$duration,\"percent\":${
    String.format(Locale.US, "%.1f", percent)
  }}"
}

private fun badgesJson(item: MediaItem): String {
  val badges = when (item.watchNextType) {
    WatchNextType.NEW -> listOf("NEW")
    WatchNextType.NEXT -> listOf("NEXT EPISODE")
    WatchNextType.WATCHLIST -> listOf("WATCHLIST")
    else -> emptyList()
  }
  return badges.joinToString(prefix = "[", postfix = "]", separator = ",") { jsonString(it) }
}

internal fun jsonString(value: String?): String {
  if (value == null) return "null"
  val sb = StringBuilder(value.length + 2).append('"')
  for (ch in value) {
    when (ch) {
      '"' -> sb.append("\\\"")
      '\\' -> sb.append("\\\\")
      '\n' -> sb.append("\\n")
      '\r' -> sb.append("\\r")
      '\t' -> sb.append("\\t")
      '\b' -> sb.append("\\b")
      '\u000C' -> sb.append("\\f")
      else -> if (ch < ' ') sb.append(String.format(Locale.US, "\\u%04x", ch.code)) else sb.append(ch)
    }
  }
  return sb.append('"').toString()
}

private fun ByteArray.toHex(): String {
  val out = StringBuilder(size * 2)
  for (b in this) out.append(String.format(Locale.US, "%02x", b.toInt() and 0xFF))
  return out.toString()
}

// ---------------------------------------------------------------------------------------------
// Minimal standard Base64 (avoids java.util.Base64 which requires API 26; minSdk is 23).
// ---------------------------------------------------------------------------------------------

private const val B64_ALPHABET = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"

internal fun base64Encode(bytes: ByteArray): String {
  val out = StringBuilder(((bytes.size + 2) / 3) * 4)
  var i = 0
  while (i < bytes.size) {
    val b0 = bytes[i++].toInt() and 0xFF
    val has1 = i < bytes.size
    val b1 = if (has1) bytes[i++].toInt() and 0xFF else 0
    val has2 = i < bytes.size
    val b2 = if (has2) bytes[i++].toInt() and 0xFF else 0
    val triple = (b0 shl 16) or (b1 shl 8) or b2
    out.append(B64_ALPHABET[(triple shr 18) and 0x3F])
    out.append(B64_ALPHABET[(triple shr 12) and 0x3F])
    out.append(if (has1) B64_ALPHABET[(triple shr 6) and 0x3F] else '=')
    out.append(if (has2) B64_ALPHABET[triple and 0x3F] else '=')
  }
  return out.toString()
}

internal fun base64Decode(text: String): ByteArray? {
  val cleaned = text.trim().trimEnd('=')
  if (cleaned.isEmpty()) return ByteArray(0)
  if (cleaned.length % 4 == 1) return null
  val out = java.io.ByteArrayOutputStream(cleaned.length * 3 / 4)
  var buffer = 0
  var bits = 0
  for (ch in cleaned) {
    val value = when (ch) {
      in 'A'..'Z' -> ch - 'A'
      in 'a'..'z' -> ch - 'a' + 26
      in '0'..'9' -> ch - '0' + 52
      '+' -> 62
      '/' -> 63
      '-' -> 62 // tolerate URL-safe input
      '_' -> 63
      else -> return null
    }
    buffer = (buffer shl 6) or value
    bits += 6
    if (bits >= 8) {
      bits -= 8
      out.write((buffer shr bits) and 0xFF)
    }
  }
  return out.toByteArray()
}
