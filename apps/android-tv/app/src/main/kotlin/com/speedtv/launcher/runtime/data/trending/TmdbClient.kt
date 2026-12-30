package com.speedtv.launcher.runtime.data.trending

import android.content.Context
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL
import java.util.concurrent.ConcurrentHashMap

/**
 * TMDB API key storage shared with the launcher settings screen.
 * Preference file "speedtv_settings", key "tmdb_api_key".
 */
object TmdbSettings {
  const val PREFS_NAME = "speedtv_settings"
  const val API_KEY_PREF = "tmdb_api_key"

  /** Returns the trimmed key from SharedPreferences, or null when absent/blank/unreadable. */
  fun readApiKey(context: Context?): String? = runCatching {
    context?.applicationContext
      ?.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
      ?.getString(API_KEY_PREF, null)
      ?.trim()
      ?.takeIf { it.isNotEmpty() }
  }.getOrNull()

  /** Stores (or clears, when null/blank) the key. Useful for a settings UI controlled elsewhere. */
  fun writeApiKey(context: Context, apiKey: String?) {
    val prefs = context.applicationContext.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
    val editor = prefs.edit()
    val trimmed = apiKey?.trim()
    if (trimmed.isNullOrEmpty()) editor.remove(API_KEY_PREF) else editor.putString(API_KEY_PREF, trimmed)
    editor.apply()
  }
}

/** Synchronous GET transport, injectable so [TmdbClient] caching/error mapping can be unit tested. */
fun interface TmdbHttpTransport {
  /** Returns the response body for [url]; throws [IOException] on transport or HTTP errors. */
  @Throws(IOException::class)
  fun get(url: String): String
}

/** Default transport: HttpURLConnection with short TV-friendly timeouts. Call from an IO thread. */
class HttpUrlConnectionTransport(
  private val connectTimeoutMs: Int = DEFAULT_TIMEOUT_MS,
  private val readTimeoutMs: Int = DEFAULT_TIMEOUT_MS,
) : TmdbHttpTransport {
  override fun get(url: String): String {
    val connection = (URL(url).openConnection() as? HttpURLConnection)
      ?: throw IOException("Unsupported TMDB URL")
    try {
      connection.requestMethod = "GET"
      connection.connectTimeout = connectTimeoutMs
      connection.readTimeout = readTimeoutMs
      connection.instanceFollowRedirects = true
      connection.setRequestProperty("Accept", "application/json")
      connection.setRequestProperty("User-Agent", USER_AGENT)
      val code = connection.responseCode
      val stream = if (code in 200..299) connection.inputStream else connection.errorStream
      val body = stream?.bufferedReader(Charsets.UTF_8)?.use { it.readText() }.orEmpty()
      if (code !in 200..299) throw IOException(httpErrorMessage(code))
      if (body.isBlank()) throw IOException("TMDB returned an empty response")
      return body
    } finally {
      connection.disconnect()
    }
  }

  companion object {
    const val DEFAULT_TIMEOUT_MS = 6_000
    private const val USER_AGENT = "SpeedTV/1.0 (Android TV)"

    fun httpErrorMessage(code: Int): String = when (code) {
      401 -> "TMDB rejected the API key. Check the key in Settings (401)"
      403 -> "TMDB refused access (403)"
      404 -> "TMDB resource not found (404)"
      429 -> "TMDB rate limit reached. Try again shortly (429)"
      in 500..599 -> "TMDB is temporarily unavailable ($code)"
      else -> "TMDB request failed (HTTP $code)"
    }
  }
}

/**
 * Self-contained TMDB v3 client for the trending movies/TV section.
 *
 * - Uses [HttpURLConnection] on [Dispatchers.IO] with ~6 s timeouts; no third-party HTTP/JSON libs.
 * - API key: explicit [explicitApiKey] when provided, otherwise "tmdb_api_key" from the
 *   "speedtv_settings" SharedPreferences file. A blank key yields [TrendingResult.Unconfigured]
 *   without touching the network.
 * - Successful non-empty responses are cached in memory per (region, mediaType) for
 *   [cacheTtlMs] (30 min by default). [TrendingResult.Success.fromCache] marks hits.
 * - Malformed JSON, HTTP errors and network failures are mapped to [TrendingResult.Failure];
 *   this call never throws (apart from coroutine cancellation).
 */
class TmdbClient(
  context: Context? = null,
  private val explicitApiKey: String? = null,
  private val transport: TmdbHttpTransport = HttpUrlConnectionTransport(),
  private val nowMs: () -> Long = { System.currentTimeMillis() },
  private val cacheTtlMs: Long = DEFAULT_CACHE_TTL_MS,
) {
  /** Test/convenience constructor with a fixed key and no SharedPreferences access. */
  constructor(apiKey: String) : this(context = null, explicitApiKey = apiKey)

  private data class CacheEntry(val items: List<TrendingItem>, val fetchedAtMs: Long)

  private val appContext: Context? = context?.applicationContext
  private val cache = ConcurrentHashMap<String, CacheEntry>()

  /** Trimmed key currently in effect, or null when the section should show "unconfigured". */
  fun resolveApiKey(): String? =
    (explicitApiKey ?: TmdbSettings.readApiKey(appContext))?.trim()?.takeIf { it.isNotEmpty() }

  /** Drops all cached pages (e.g. after the user edits the key in Settings). */
  fun clearCache() {
    cache.clear()
  }

  suspend fun fetchTrending(region: TrendingRegion, mediaType: MediaType): TrendingResult =
    withContext(Dispatchers.IO) {
      val apiKey = resolveApiKey() ?: return@withContext TrendingResult.Unconfigured
      val key = "${region.name}:${mediaType.name}"
      val startedAtMs = nowMs()
      cache[key]?.let { entry ->
        val age = startedAtMs - entry.fetchedAtMs
        if (age in 0 until cacheTtlMs) {
          return@withContext TrendingResult.Success(entry.items, fromCache = true)
        }
      }

      try {
        val url = TmdbUrls.build(region, mediaType, apiKey)
        val json = transport.get(url)
        val parsed = when (region) {
          TrendingRegion.GLOBAL -> parseTrendingResponse(json, mediaType, region)
          TrendingRegion.US, TrendingRegion.CHINA -> parseDiscoverResponse(json, mediaType, region)
        }
        if (parsed.isNotEmpty()) {
          cache[key] = CacheEntry(parsed, startedAtMs)
        } else {
          // Don't pin an empty page for 30 minutes; the next visit retries.
          cache.remove(key)
        }
        TrendingResult.Success(parsed, fromCache = false)
      } catch (e: CancellationException) {
        throw e
      } catch (e: TrendingParseException) {
        TrendingResult.Failure("Could not read TMDB response: ${e.message ?: "malformed JSON"}")
      } catch (e: Exception) {
        TrendingResult.Failure(e.message?.takeIf { it.isNotBlank() } ?: "Could not reach TMDB")
      }
    }

  companion object {
    const val DEFAULT_CACHE_TTL_MS = 30 * 60 * 1000L
  }
}
