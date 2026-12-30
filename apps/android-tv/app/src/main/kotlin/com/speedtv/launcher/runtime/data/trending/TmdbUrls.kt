package com.speedtv.launcher.runtime.data.trending

import java.net.URLEncoder

/**
 * Pure TMDB v3 URL builder (no Android APIs, no network) so the exact endpoint and query
 * parameters can be unit tested.
 *
 * Endpoints:
 *  - GLOBAL: /trending/{movie|tv}/week
 *  - US:     /discover/{movie|tv}?with_origin_country=US&sort_by=popularity.desc&language=en-US
 *  - CHINA:  /discover/{movie|tv}?with_original_language=zh&region=CN&sort_by=popularity.desc&language=zh-CN
 * Every request also carries api_key, include_adult=false and page.
 */
object TmdbUrls {
  const val BASE_URL = "https://api.themoviedb.org/3"
  const val POSTER_BASE_URL = "https://image.tmdb.org/t/p/w500"
  const val BACKDROP_BASE_URL = "https://image.tmdb.org/t/p/w780"
  const val API_KEY_PARAM = "api_key"
  const val GLOBAL_LANGUAGE = "en-US"
  const val CHINA_LANGUAGE = "zh-CN"

  fun build(
    region: TrendingRegion,
    mediaType: MediaType,
    apiKey: String,
    page: Int = 1,
    period: TrendingPeriod = TrendingPeriod.WEEK,
    sort: TrendingSort = TrendingSort.POPULAR,
    category: TrendingCategory = TrendingCategory.ALL,
  ): String {
    require(page >= 1) { "page must be >= 1" }
    val params = LinkedHashMap<String, String>()
    val trimmedKey = apiKey.trim()
    if (trimmedKey.isNotEmpty()) params[API_KEY_PARAM] = trimmedKey
    val pureTrending = region == TrendingRegion.GLOBAL &&
      sort == TrendingSort.POPULAR && category == TrendingCategory.ALL

    val path: String
    if (pureTrending) {
      path = "/trending/${mediaType.tmdbPath}/${period.path}"
      params["language"] = GLOBAL_LANGUAGE
    } else {
      path = "/discover/${mediaType.tmdbPath}"
      when (region) {
        TrendingRegion.GLOBAL -> params["language"] = GLOBAL_LANGUAGE
        TrendingRegion.US -> {
          params["with_origin_country"] = "US"
          params["language"] = GLOBAL_LANGUAGE
        }
        TrendingRegion.CHINA -> {
          params["with_original_language"] = "zh"
          params["region"] = "CN"
          params["language"] = CHINA_LANGUAGE
        }
      }
      params["sort_by"] = when (sort) {
        TrendingSort.POPULAR -> "popularity.desc"
        TrendingSort.TOP_RATED -> "vote_average.desc"
        TrendingSort.NEWEST -> if (mediaType == MediaType.MOVIE) "primary_release_date.desc" else "first_air_date.desc"
      }
      if (sort == TrendingSort.TOP_RATED) params["vote_count.gte"] = "200"
      val genres = if (mediaType == MediaType.MOVIE) category.movieGenres else category.tvGenres
      if (!genres.isNullOrBlank()) params["with_genres"] = genres
    }
    params["include_adult"] = "false"
    params["page"] = page.toString()

    val query = params.entries.joinToString("&") { (name, value) -> "$name=${encode(value)}" }
    return "$BASE_URL$path?$query"
  }

  private fun encode(value: String): String = URLEncoder.encode(value, Charsets.UTF_8.name())
}
