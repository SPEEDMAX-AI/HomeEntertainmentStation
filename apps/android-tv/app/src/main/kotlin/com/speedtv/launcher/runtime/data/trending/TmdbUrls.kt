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
  ): String {
    require(page >= 1) { "page must be >= 1" }
    val params = LinkedHashMap<String, String>()
    val trimmedKey = apiKey.trim()
    if (trimmedKey.isNotEmpty()) params[API_KEY_PARAM] = trimmedKey

    val path: String
    when (region) {
      TrendingRegion.GLOBAL -> {
        path = "/trending/${mediaType.tmdbPath}/week"
        params["language"] = GLOBAL_LANGUAGE
      }
      TrendingRegion.US -> {
        path = "/discover/${mediaType.tmdbPath}"
        params["with_origin_country"] = "US"
        params["sort_by"] = "popularity.desc"
        params["language"] = GLOBAL_LANGUAGE
      }
      TrendingRegion.CHINA -> {
        path = "/discover/${mediaType.tmdbPath}"
        params["with_original_language"] = "zh"
        params["region"] = "CN"
        params["sort_by"] = "popularity.desc"
        params["language"] = CHINA_LANGUAGE
      }
    }
    params["include_adult"] = "false"
    params["page"] = page.toString()

    val query = params.entries.joinToString("&") { (name, value) -> "$name=${encode(value)}" }
    return "$BASE_URL$path?$query"
  }

  private fun encode(value: String): String = URLEncoder.encode(value, Charsets.UTF_8.name())
}
