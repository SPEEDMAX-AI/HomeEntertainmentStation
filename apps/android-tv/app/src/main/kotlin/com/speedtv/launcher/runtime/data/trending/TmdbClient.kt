package com.speedtv.launcher.runtime.data.trending

import android.content.Context
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.io.File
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
    runCatching { appContext?.filesDir?.let { File(it, "trending_cache").deleteRecursively() } }
  }

  suspend fun fetchTrending(
    region: TrendingRegion,
    mediaType: MediaType,
    period: TrendingPeriod = TrendingPeriod.WEEK,
    sort: TrendingSort = TrendingSort.POPULAR,
    category: TrendingCategory = TrendingCategory.ALL,
  ): TrendingResult =
    withContext(Dispatchers.IO) {
      val apiKey = resolveApiKey() ?: return@withContext TrendingResult.Unconfigured
      // One base list (popularity order, no genre filter) is cached per
      // region/type/time window for 3 days. Every sort/category combination is
      // derived locally from that top-200 list, so filters do not call TMDB.
      val effectivePeriod = if (region == TrendingRegion.GLOBAL) period else TrendingPeriod.WEEK
      val key = "base:${region.name}:${mediaType.name}:${effectivePeriod.name}"
      val startedAtMs = nowMs()
      cache[key]?.let { entry ->
        if (startedAtMs - entry.fetchedAtMs in 0 until cacheTtlMs) {
          return@withContext TrendingResult.Success(derive(entry.items, sort, category), fromCache = true)
        }
      }
      if (appContext != null) {
        readDisk(key, startedAtMs)?.let { items ->
          cache[key] = CacheEntry(items, startedAtMs)
          return@withContext TrendingResult.Success(derive(items, sort, category), fromCache = true)
        }
      }

      try {
        val collected = LinkedHashMap<Int, TrendingItem>()
        val maxPages = if (appContext != null) MAX_CACHED_PAGES else 1
        var page = 1
        while (page <= maxPages) {
          val url = TmdbUrls.build(
            region, mediaType, apiKey,
            page = page,
            period = effectivePeriod,
            sort = TrendingSort.POPULAR,
            category = TrendingCategory.ALL,
          )
          val json = transport.get(url)
          val parsed = if (url.contains("/discover/")) {
            parseDiscoverResponse(json, mediaType, region)
          } else {
            parseTrendingResponse(json, mediaType, region)
          }
          parsed.forEach { collected.putIfAbsent(it.id, it) }
          if (parsed.size < 20) break
          page++
        }
        val base = collected.values.toList().take(MAX_CACHED_ITEMS)
        if (base.isNotEmpty()) {
          cache[key] = CacheEntry(base, startedAtMs)
          if (appContext != null) writeDisk(key, base)
        } else {
          cache.remove(key)
        }
        TrendingResult.Success(derive(base, sort, category), fromCache = false)
      } catch (e: CancellationException) {
        throw e
      } catch (e: TrendingParseException) {
        TrendingResult.Failure("Could not read TMDB response: ${e.message ?: "malformed JSON"}")
      } catch (e: Exception) {
        TrendingResult.Failure(e.message?.takeIf { it.isNotBlank() } ?: "Could not reach TMDB")
      }
    }

  /** Local sort/category derivation from the cached top-200 base list. */
  private fun derive(items: List<TrendingItem>, sort: TrendingSort, category: TrendingCategory): List<TrendingItem> {
    val wanted = when (category) {
      TrendingCategory.ALL -> emptySet()
      else -> {
        // Movie/TV genre ids share ids for most categories; include both lists.
        val movie = category.movieGenres?.split(',')?.mapNotNull { it.trim().toIntOrNull() }.orEmpty()
        val tv = category.tvGenres?.split(',')?.mapNotNull { it.trim().toIntOrNull() }.orEmpty()
        (movie + tv).toSet()
      }
    }
    val filtered = if (wanted.isEmpty()) items else items.filter { item -> item.genreIds.any { it in wanted } }
    val sorted = when (sort) {
      TrendingSort.POPULAR -> filtered
      TrendingSort.TOP_RATED -> filtered.sortedByDescending { it.voteAverage }
      TrendingSort.NEWEST -> filtered.sortedByDescending { it.releaseDate ?: "" }
    }
    return sorted.take(MAX_CACHED_ITEMS)
  }

  private fun cacheFile(key: String): File? {
    val dir = appContext?.filesDir?.let { File(it, "trending_cache") } ?: return null
    return File(dir, key.replace(':', '_') + ".json")
  }

  private fun readDisk(key: String, nowMs: Long): List<TrendingItem>? = runCatching {
    val file = cacheFile(key) ?: return null
    if (!file.isFile) return null
    if (nowMs - file.lastModified() !in 0 until cacheTtlMs) return null
    val array = org.json.JSONArray(file.readText())
    val items = ArrayList<TrendingItem>(array.length())
    for (i in 0 until array.length()) {
      val o = array.optJSONObject(i) ?: continue
      val genres = o.optJSONArray("genreIds")?.let { arr ->
        (0 until arr.length()).mapNotNull { arr.optInt(it).takeIf { id -> id > 0 } }
      }.orEmpty()
      items += TrendingItem(
        id = o.optInt("id"),
        title = o.optString("title"),
        overview = o.optString("overview"),
        posterUrl = o.optString("posterUrl").takeIf { it.isNotBlank() && !o.isNull("posterUrl") },
        backdropUrl = o.optString("backdropUrl").takeIf { it.isNotBlank() && !o.isNull("backdropUrl") },
        releaseDate = o.optString("releaseDate").takeIf { it.isNotBlank() && !o.isNull("releaseDate") },
        year = o.optString("year").takeIf { it.isNotBlank() && !o.isNull("year") },
        voteAverage = o.optDouble("voteAverage", 0.0),
        mediaType = MediaType.valueOf(o.optString("mediaType", "MOVIE")),
        regionLabel = o.optString("regionLabel", "GLOBAL"),
        genreIds = genres,
      )
    }
    items.takeIf { it.isNotEmpty() }
  }.getOrNull()

  private fun writeDisk(key: String, items: List<TrendingItem>) {
    runCatching {
      val file = cacheFile(key) ?: return
      file.parentFile?.mkdirs()
      val array = org.json.JSONArray()
      items.forEach { item ->
        array.put(org.json.JSONObject().apply {
          put("id", item.id)
          put("title", item.title)
          put("overview", item.overview)
          put("posterUrl", item.posterUrl ?: org.json.JSONObject.NULL)
          put("backdropUrl", item.backdropUrl ?: org.json.JSONObject.NULL)
          put("releaseDate", item.releaseDate ?: org.json.JSONObject.NULL)
          put("year", item.year ?: org.json.JSONObject.NULL)
          put("voteAverage", item.voteAverage)
          put("mediaType", item.mediaType.name)
          put("regionLabel", item.regionLabel)
          put("genreIds", org.json.JSONArray(item.genreIds))
        })
      }
      file.writeText(array.toString())
    }
  }

  companion object {
    // Local top-200 cache is kept for 3 days; filters derive from it for free.
    const val DEFAULT_CACHE_TTL_MS = 3L * 24L * 60L * 60L * 1000L
    private const val MAX_CACHED_PAGES = 10
    private const val MAX_CACHED_ITEMS = 200
  }
}
