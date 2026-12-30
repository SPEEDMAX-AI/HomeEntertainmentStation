package com.speedtv.launcher.runtime.data.trending

import java.util.Locale

/** Market selector for the trending feed. GLOBAL uses /trending, the others use /discover. */
enum class TrendingRegion(val label: String, val flag: String) {
  GLOBAL("GLOBAL", "🌍"),
  US("US", "🇺🇸"),
  CHINA("CHINA", "🇨🇳"),
}

/** Time window for trending (applies to the GLOBAL trending endpoint). */
enum class TrendingPeriod(val label: String, val path: String) {
  TODAY("TODAY", "day"),
  WEEK("WEEK", "week"),
}

/** Ordering used when a filter requires /discover. */
enum class TrendingSort(val label: String) {
  POPULAR("POPULAR"),
  TOP_RATED("TOP RATED"),
  NEWEST("NEWEST"),
}

/** Genre / audience filter. KIDS maps to animation + family. */
enum class TrendingCategory(val label: String, val movieGenres: String?, val tvGenres: String?) {
  ALL("ALL", null, null),
  KIDS("KIDS", "16,10751", "16,10751,10762"),
  ACTION("ACTION", "28", "10759"),
  COMEDY("COMEDY", "35", "35"),
  ANIMATION("ANIMATION", "16", "16"),
  DRAMA("DRAMA", "18", "18"),
  HORROR("HORROR", "27", "9648"),
}

/** TMDB media kind. [toggleLabel] is the chip caption used by the UI. */
enum class MediaType(val toggleLabel: String, val tmdbPath: String) {
  MOVIE("MOVIES", "movie"),
  TV("TV", "tv"),
}

/**
 * One normalized TMDB entry, shared by trending and discover responses.
 *
 * [releaseDate] is the full TMDB date string (movie `release_date` or TV `first_air_date`);
 * [year] is its 4-digit prefix when the date is well formed. TV entries use `name` as [title].
 */
data class TrendingItem(
  val id: Int,
  val title: String,
  val overview: String,
  /** Full poster URL (https://image.tmdb.org/t/p/w500 + poster_path), or null when TMDB has no art. */
  val posterUrl: String?,
  /** Full 16:9 backdrop URL (https://image.tmdb.org/t/p/w780 + backdrop_path), or null. */
  val backdropUrl: String?,
  val releaseDate: String?,
  val year: String?,
  val voteAverage: Double,
  val mediaType: MediaType,
  /** Market label the item was fetched for ("GLOBAL", "US", "CHINA"). */
  val regionLabel: String,
  /** TMDB genre ids used for local category filtering (no extra API calls). */
  val genreIds: List<Int> = emptyList(),
) {
  /** One-decimal TMDB score, or an em dash when TMDB has no votes yet. */
  val ratingLabel: String
    get() = if (voteAverage > 0.0) String.format(Locale.US, "%.1f", voteAverage) else "—"
}

/** Outcome of [TmdbClient.fetchTrending]. */
sealed interface TrendingResult {
  data class Success(val items: List<TrendingItem>, val fromCache: Boolean = false) : TrendingResult

  data class Failure(val message: String) : TrendingResult

  data object Unconfigured : TrendingResult

  /**
   * Never returned by the client; callers can publish it while a request is in flight
   * so [com.speedtv.launcher.ui.insights.TrendingSection] shows its loading state.
   */
  data object Loading : TrendingResult
}

/** Raised by the pure parsers when a TMDB payload is not valid JSON or lacks `results`. */
class TrendingParseException(message: String) : Exception(message)
