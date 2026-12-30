package com.speedtv.launcher.runtime.data.trending

import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.util.Locale
import java.util.concurrent.ConcurrentHashMap

/** One cast entry from TMDB `credits.cast`. */
data class TrendingCastMember(
  val name: String,
  val character: String?,
)

/** Full TMDB detail payload used by the movie/TV detail page. */
data class TrendingDetails(
  val id: Int,
  val mediaType: MediaType,
  val title: String,
  val tagline: String?,
  val overview: String,
  val releaseDate: String?,
  val year: String?,
  val voteAverage: Double,
  val voteCount: Int,
  /** "2h 08m" for movies, "45m / episode" for TV when known. */
  val runtimeLabel: String?,
  val status: String?,
  val genres: List<String>,
  val cast: List<TrendingCastMember>,
  val posterUrl: String?,
  val backdropUrl: String?,
  /** TV only: "2 SEASONS · 16 EPISODES". */
  val seasonsLabel: String?,
  val countries: List<String>,
) {
  val ratingLabel: String
    get() = if (voteAverage > 0.0) String.format(Locale.US, "%.1f", voteAverage) else "—"
}

sealed interface TrendingDetailsResult {
  data object Loading : TrendingDetailsResult
  data class Success(val details: TrendingDetails, val fromCache: Boolean = false) : TrendingDetailsResult
  data class Failure(val message: String) : TrendingDetailsResult
}

/** TMDB details endpoint with credits appended in the same request. */
fun buildDetailsUrl(mediaType: MediaType, id: Int, apiKey: String): String {
  val path = if (mediaType == MediaType.MOVIE) "movie" else "tv"
  return "${TmdbUrls.BASE_URL}/$path/$id?api_key=${apiKey.trim()}&append_to_response=credits&language=en-US"
}

private fun Any?.dMap(): Map<String, Any?>? = this as? Map<String, Any?>
private fun Any?.dList(): List<*>? = this as? List<*>

private fun Map<String, Any?>.dStr(key: String): String? =
  (this[key] as? String)?.trim()?.takeIf { it.isNotEmpty() }

private fun Map<String, Any?>.dNum(key: String): Double? = when (val v = this[key]) {
  is Number -> v.toDouble().takeIf { it.isFinite() }
  is String -> v.toDoubleOrNull()?.takeIf { it.isFinite() }
  else -> null
}

private fun Map<String, Any?>.dInt(key: String): Int? = dNum(key)?.toInt()

/** Pure parser for `/movie/{id}` or `/tv/{id}?append_to_response=credits`. */
fun parseDetailsResponse(json: String, mediaType: MediaType, fallback: TrendingItem? = null): TrendingDetails {
  val root = try {
    TmdbJson.parseObject(json)
  } catch (e: Exception) {
    throw TrendingParseException("Malformed details JSON: ${e.message ?: "parse error"}")
  }
  val id = root.dInt("id")?.takeIf { it > 0 } ?: fallback?.id
    ?: throw TrendingParseException("Details response is missing the id")
  val title = when (mediaType) {
    MediaType.MOVIE -> root.dStr("title") ?: root.dStr("original_title")
    MediaType.TV -> root.dStr("name") ?: root.dStr("original_name") ?: root.dStr("title")
  } ?: fallback?.title ?: "Untitled"
  val date = when (mediaType) {
    MediaType.MOVIE -> root.dStr("release_date") ?: root.dStr("first_air_date")
    MediaType.TV -> root.dStr("first_air_date") ?: root.dStr("release_date")
  }
  val genres = root["genres"].dList().orEmpty().mapNotNull { entry ->
    entry.dMap()?.dStr("name")
  }
  val cast = root["credits"].dMap()?.get("cast").dList().orEmpty().mapNotNull { entry ->
    val member = entry.dMap() ?: return@mapNotNull null
    val name = member.dStr("name") ?: return@mapNotNull null
    TrendingCastMember(name = name, character = member.dStr("character"))
  }.take(8)
  val countries = root["production_countries"].dList().orEmpty().mapNotNull { entry ->
    entry.dMap()?.dStr("name")
  }
  val runtimeMinutes = when (mediaType) {
    MediaType.MOVIE -> root.dInt("runtime")?.takeIf { it > 0 }
    MediaType.TV -> root["episode_run_time"].dList().orEmpty().firstOrNull().let { v ->
      when (v) {
        is Number -> v.toInt().takeIf { it > 0 }
        is String -> v.toIntOrNull()?.takeIf { it > 0 }
        else -> null
      }
    }
  }
  val runtimeLabel = runtimeMinutes?.let { minutes ->
    val h = minutes / 60
    val m = minutes % 60
    when {
      mediaType == MediaType.TV -> "${minutes}m / episode"
      h > 0 && m > 0 -> "${h}h ${String.format(Locale.US, "%02d", m)}m"
      h > 0 -> "${h}h"
      else -> "${m}m"
    }
  }
  val seasonsLabel = if (mediaType == MediaType.TV) {
    val seasons = root.dInt("number_of_seasons")?.takeIf { it > 0 }
    val episodes = root.dInt("number_of_episodes")?.takeIf { it > 0 }
    listOfNotNull(
      seasons?.let { "$it SEASON${if (it == 1) "" else "S"}" },
      episodes?.let { "$it EPISODE${if (it == 1) "" else "S"}" },
    ).joinToString(" · ").takeIf { it.isNotEmpty() }
  } else {
    null
  }
  return TrendingDetails(
    id = id,
    mediaType = mediaType,
    title = title,
    tagline = root.dStr("tagline"),
    overview = root.dStr("overview") ?: fallback?.overview.orEmpty(),
    releaseDate = date,
    year = date?.take(4),
    voteAverage = (root.dNum("vote_average") ?: fallback?.voteAverage ?: 0.0).coerceIn(0.0, 10.0),
    voteCount = root.dInt("vote_count") ?: 0,
    runtimeLabel = runtimeLabel,
    status = root.dStr("status"),
    genres = genres,
    cast = cast,
    posterUrl = root.dStr("poster_path")?.let { TmdbUrls.POSTER_BASE_URL + it } ?: fallback?.posterUrl,
    backdropUrl = root.dStr("backdrop_path")?.let { TmdbUrls.BACKDROP_BASE_URL + it } ?: fallback?.backdropUrl,
    seasonsLabel = seasonsLabel,
    countries = countries,
  )
}

/**
 * Loads and caches full details for a trending title (one request per title per app session).
 * Never throws apart from coroutine cancellation; failures are mapped to [TrendingDetailsResult.Failure].
 */
class TrendingDetailsLoader(
  private val transport: TmdbHttpTransport,
  private val apiKeyProvider: () -> String?,
) {
  private val cache = ConcurrentHashMap<String, TrendingDetails>()

  suspend fun load(item: TrendingItem): TrendingDetailsResult = withContext(Dispatchers.IO) {
    val key = "${item.mediaType.name}:${item.id}"
    cache[key]?.let { return@withContext TrendingDetailsResult.Success(it, fromCache = true) }
    val apiKey = apiKeyProvider()?.trim()?.takeIf { it.isNotEmpty() }
      ?: return@withContext TrendingDetailsResult.Failure("Add TMDB API key in Settings")
    try {
      val json = transport.get(buildDetailsUrl(item.mediaType, item.id, apiKey))
      val details = parseDetailsResponse(json, item.mediaType, item)
      cache[key] = details
      TrendingDetailsResult.Success(details, fromCache = false)
    } catch (e: CancellationException) {
      throw e
    } catch (e: TrendingParseException) {
      TrendingDetailsResult.Failure("Could not read movie details: ${e.message ?: "malformed JSON"}")
    } catch (e: Exception) {
      TrendingDetailsResult.Failure(e.message?.takeIf { it.isNotBlank() } ?: "Could not reach TMDB")
    }
  }

  fun clearCache() = cache.clear()
}
