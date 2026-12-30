package com.speedtv.launcher.runtime.data.trending

/**
 * Pure mapping from TMDB list payloads (`/trending/{movie|tv}/week` and `/discover/{movie|tv}`)
 * to [TrendingItem]s. No Android APIs are touched so these run in plain JVM unit tests.
 *
 * Contract: the payload must be a JSON object with a `results` array, otherwise
 * [TrendingParseException] is thrown (the client maps that to [TrendingResult.Failure]).
 * Individual entries that are not objects or lack a positive `id`/title are skipped rather
 * than failing the whole page.
 */
fun parseTrendingResponse(
  json: String,
  mediaType: MediaType,
  region: TrendingRegion = TrendingRegion.GLOBAL,
): List<TrendingItem> = parseResults(json, mediaType, region)

/** Discover responses share the trending list shape; [region] only labels the items. */
fun parseDiscoverResponse(
  json: String,
  mediaType: MediaType,
  region: TrendingRegion = TrendingRegion.GLOBAL,
): List<TrendingItem> = parseResults(json, mediaType, region)

private fun parseResults(json: String, mediaType: MediaType, region: TrendingRegion): List<TrendingItem> {
  val root = TmdbJson.parseObject(json)
  val results = root["results"] as? List<*>
    ?: throw TrendingParseException("TMDB response is missing the results list")
  return results.mapNotNull { entry ->
    // TmdbJson always builds LinkedHashMap<String, Any?>, so the cast is safe by construction.
    @Suppress("UNCHECKED_CAST")
    val objectEntry = entry as? Map<String, Any?> ?: return@mapNotNull null
    toTrendingItem(objectEntry, mediaType, region)
  }
}

private fun toTrendingItem(raw: Map<String, Any?>, mediaType: MediaType, region: TrendingRegion): TrendingItem? {
  val id = raw.intOrNull("id")?.takeIf { it > 0 } ?: return null
  val title = when (mediaType) {
    MediaType.MOVIE -> raw.stringOrNull("title") ?: raw.stringOrNull("original_title")
    MediaType.TV -> raw.stringOrNull("name") ?: raw.stringOrNull("original_name") ?: raw.stringOrNull("title")
  } ?: return null
  val releaseDate = when (mediaType) {
    MediaType.MOVIE -> raw.stringOrNull("release_date") ?: raw.stringOrNull("first_air_date")
    MediaType.TV -> raw.stringOrNull("first_air_date") ?: raw.stringOrNull("release_date")
  }
  val genreIds = (raw["genre_ids"] as? List<*>)?.mapNotNull { entry ->
    when (entry) {
      is Number -> entry.toInt()
      is String -> entry.toIntOrNull()
      else -> null
    }
  }.orEmpty()
  return TrendingItem(
    id = id,
    title = title,
    overview = raw.stringOrNull("overview").orEmpty(),
    posterUrl = imageUrl(raw.stringOrNull("poster_path"), TmdbUrls.POSTER_BASE_URL),
    backdropUrl = imageUrl(raw.stringOrNull("backdrop_path"), TmdbUrls.BACKDROP_BASE_URL),
    releaseDate = releaseDate,
    year = releaseDate?.let(::yearOf),
    voteAverage = (raw.doubleOrNull("vote_average") ?: 0.0).coerceIn(0.0, 10.0),
    mediaType = mediaType,
    regionLabel = region.label,
    genreIds = genreIds,
  )
}

/** Joins an image base with a TMDB size-less path ("/abc.jpg"); blank paths mean "no art". */
internal fun imageUrl(path: String?, baseUrl: String): String? {
  val trimmed = path?.trim()?.takeIf { it.isNotEmpty() } ?: return null
  return baseUrl.trimEnd('/') + "/" + trimmed.trimStart('/')
}

private fun yearOf(date: String): String? {
  val prefix = date.trim().take(4)
  return prefix.takeIf { it.length == 4 && it.all { ch -> ch in '0'..'9' } }
}

private fun Map<String, Any?>.stringOrNull(key: String): String? =
  (this[key] as? String)?.trim()?.takeIf { it.isNotEmpty() }

private fun Map<String, Any?>.intOrNull(key: String): Int? = when (val value = this[key]) {
  is Number -> value.toInt()
  is String -> value.trim().toIntOrNull()
  else -> null
}

private fun Map<String, Any?>.doubleOrNull(key: String): Double? = when (val value = this[key]) {
  is Number -> value.toDouble()
  is String -> value.trim().toDoubleOrNull()
  else -> null
}?.takeIf { it.isFinite() }
