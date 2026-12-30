package com.speedtv.launcher.runtime.data.trending

import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Assert.fail
import org.junit.Test
import java.io.IOException
import java.net.URLDecoder

/**
 * Pure JVM tests for the TMDB parsing, URL building and caching layers.
 * No Android framework classes are touched, so these run without Robolectric.
 */
class TmdbParsingTest {

  // ---------------------------------------------------------------------------------------------
  // Fixtures (shaped like real TMDB v3 list responses, trimmed to the used fields)
  // ---------------------------------------------------------------------------------------------

  private val trendingMoviesJson = """
    {
      "page": 1,
      "results": [
        {
          "adult": false,
          "backdrop_path": "/backdropA.jpg",
          "genre_ids": [28, 878],
          "id": 101,
          "original_language": "en",
          "original_title": "Original A",
          "overview": "A hero returns.",
          "popularity": 1234.5,
          "poster_path": "/posterA.jpg",
          "release_date": "2026-07-04",
          "title": "Movie A",
          "video": false,
          "vote_average": 8.123,
          "vote_count": 4200
        },
        {
          "id": 102,
          "title": "Movie B",
          "overview": "",
          "poster_path": null,
          "backdrop_path": "",
          "release_date": "",
          "vote_average": 0
        }
      ],
      "total_pages": 20,
      "total_results": 400
    }
  """.trimIndent()

  private val trendingTvJson = """
    {
      "page": 1,
      "results": [
        {
          "id": 201,
          "name": "Series A",
          "original_name": "Serie A",
          "overview": "Line one\nLine two \u00e9 \"quoted\" \\ slash",
          "first_air_date": "2025-02-14",
          "poster_path": "/tvA.jpg",
          "backdrop_path": "/tvA-back.jpg",
          "vote_average": 7.456,
          "media_type": "tv"
        },
        {
          "id": 202,
          "original_name": "Fallback Name",
          "first_air_date": "2023",
          "vote_average": 9
        }
      ],
      "total_pages": 1,
      "total_results": 2
    }
  """.trimIndent()

  private val discoverMoviesUsJson = """
    {
      "page": 1,
      "results": [
        {
          "id": 301,
          "title": "US Movie",
          "overview": "Made in the USA.",
          "poster_path": "poster-no-slash.jpg",
          "backdrop_path": null,
          "release_date": "2024-11-01",
          "vote_average": 6.8
        },
        {
          "id": 302,
          "title": "Second US Movie",
          "overview": "",
          "poster_path": "/us2.jpg",
          "backdrop_path": "/us2-back.jpg",
          "release_date": "2022-01-15",
          "vote_average": "7.5"
        }
      ],
      "total_pages": 5,
      "total_results": 100
    }
  """.trimIndent()

  private val discoverTvUsJson = """
    {
      "page": 1,
      "results": [
        {
          "id": 401,
          "name": "US Show",
          "overview": "A show.",
          "poster_path": "/usShow.jpg",
          "backdrop_path": "/usShow-back.jpg",
          "first_air_date": "2024-09-20",
          "vote_average": 7.2
        },
        {
          "id": 402,
          "name": "Second US Show",
          "first_air_date": "",
          "poster_path": null,
          "vote_average": 0
        }
      ],
      "total_pages": 1,
      "total_results": 2
    }
  """.trimIndent()

  private val discoverMoviesChinaJson = """
    {
      "page": 1,
      "results": [
        {
          "id": 501,
          "title": "流浪地球3",
          "overview": "科幻电影",
          "poster_path": "/wandering.jpg",
          "release_date": "2027-02-05",
          "vote_average": 8.4
        }
      ],
      "total_pages": 1,
      "total_results": 1
    }
  """.trimIndent()

  // ---------------------------------------------------------------------------------------------
  // parseTrendingResponse
  // ---------------------------------------------------------------------------------------------

  @Test
  fun `trending movie response maps all fields to TrendingItem`() {
    val items = parseTrendingResponse(trendingMoviesJson, MediaType.MOVIE)
    assertEquals(2, items.size)

    val first = items[0]
    assertEquals(101, first.id)
    assertEquals("Movie A", first.title)
    assertEquals("A hero returns.", first.overview)
    assertEquals("https://image.tmdb.org/t/p/w500/posterA.jpg", first.posterUrl)
    assertEquals("https://image.tmdb.org/t/p/w780/backdropA.jpg", first.backdropUrl)
    assertEquals("2026-07-04", first.releaseDate)
    assertEquals("2026", first.year)
    assertEquals(8.123, first.voteAverage, 0.0)
    assertEquals(MediaType.MOVIE, first.mediaType)
    assertEquals("GLOBAL", first.regionLabel)
    assertEquals("8.1", first.ratingLabel)

    val second = items[1]
    assertEquals(102, second.id)
    assertEquals("Movie B", second.title)
    assertNull(second.posterUrl)
    assertNull(second.backdropUrl)
    assertNull(second.releaseDate)
    assertNull(second.year)
    assertEquals(0.0, second.voteAverage, 0.0)
    assertEquals("—", second.ratingLabel)
  }

  @Test
  fun `trending tv response uses name first_air_date and decodes escapes`() {
    val items = parseTrendingResponse(trendingTvJson, MediaType.TV)
    assertEquals(2, items.size)

    val first = items[0]
    assertEquals(201, first.id)
    assertEquals("Series A", first.title)
    assertEquals("Line one\nLine two é \"quoted\" \\ slash", first.overview)
    assertEquals("https://image.tmdb.org/t/p/w500/tvA.jpg", first.posterUrl)
    assertEquals("https://image.tmdb.org/t/p/w780/tvA-back.jpg", first.backdropUrl)
    assertEquals("2025-02-14", first.releaseDate)
    assertEquals("2025", first.year)
    assertEquals(7.456, first.voteAverage, 0.0)
    assertEquals(MediaType.TV, first.mediaType)
    assertEquals("GLOBAL", first.regionLabel)
    assertEquals("7.5", first.ratingLabel)

    val second = items[1]
    assertEquals(202, second.id)
    assertEquals("Fallback Name", second.title)
    assertEquals("2023", second.releaseDate)
    assertEquals("2023", second.year)
    assertNull(second.posterUrl)
    assertEquals(9.0, second.voteAverage, 0.0)
    assertEquals("9.0", second.ratingLabel)
  }

  // ---------------------------------------------------------------------------------------------
  // parseDiscoverResponse
  // ---------------------------------------------------------------------------------------------

  @Test
  fun `discover movie response maps items and labels the region`() {
    val items = parseDiscoverResponse(discoverMoviesUsJson, MediaType.MOVIE, TrendingRegion.US)
    assertEquals(2, items.size)

    val first = items[0]
    assertEquals(301, first.id)
    assertEquals("US Movie", first.title)
    assertEquals("Made in the USA.", first.overview)
    // Leading slash is inserted when TMDB returns a bare path.
    assertEquals("https://image.tmdb.org/t/p/w500/poster-no-slash.jpg", first.posterUrl)
    assertNull(first.backdropUrl)
    assertEquals("2024-11-01", first.releaseDate)
    assertEquals("2024", first.year)
    assertEquals(6.8, first.voteAverage, 0.0)
    assertEquals(MediaType.MOVIE, first.mediaType)
    assertEquals("US", first.regionLabel)

    val second = items[1]
    assertEquals(302, second.id)
    // String-encoded numbers are tolerated.
    assertEquals(7.5, second.voteAverage, 0.0)
    assertEquals("2022", second.year)
    assertEquals("7.5", second.ratingLabel)
    assertEquals("US", second.regionLabel)
  }

  @Test
  fun `discover tv response maps name and first_air_date`() {
    val items = parseDiscoverResponse(discoverTvUsJson, MediaType.TV, TrendingRegion.US)
    assertEquals(2, items.size)

    val first = items[0]
    assertEquals(401, first.id)
    assertEquals("US Show", first.title)
    assertEquals("https://image.tmdb.org/t/p/w500/usShow.jpg", first.posterUrl)
    assertEquals("https://image.tmdb.org/t/p/w780/usShow-back.jpg", first.backdropUrl)
    assertEquals("2024-09-20", first.releaseDate)
    assertEquals("2024", first.year)
    assertEquals(7.2, first.voteAverage, 0.0)
    assertEquals(MediaType.TV, first.mediaType)
    assertEquals("US", first.regionLabel)

    val second = items[1]
    assertEquals(402, second.id)
    assertEquals("Second US Show", second.title)
    assertNull(second.releaseDate)
    assertNull(second.year)
    assertNull(second.posterUrl)
  }

  @Test
  fun `discover china response keeps unicode text and china label`() {
    val items = parseDiscoverResponse(discoverMoviesChinaJson, MediaType.MOVIE, TrendingRegion.CHINA)
    assertEquals(1, items.size)
    val item = items.single()
    assertEquals(501, item.id)
    assertEquals("流浪地球3", item.title)
    assertEquals("科幻电影", item.overview)
    assertEquals("https://image.tmdb.org/t/p/w500/wandering.jpg", item.posterUrl)
    assertEquals("2027", item.year)
    assertEquals("CHINA", item.regionLabel)
  }

  @Test
  fun `default region label is GLOBAL when not supplied`() {
    val items = parseDiscoverResponse(discoverMoviesUsJson, MediaType.MOVIE)
    assertTrue(items.isNotEmpty())
    assertTrue(items.all { it.regionLabel == "GLOBAL" })
  }

  // ---------------------------------------------------------------------------------------------
  // Malformed / defensive parsing
  // ---------------------------------------------------------------------------------------------

  private fun assertParseFails(json: String, mediaType: MediaType = MediaType.MOVIE) {
    for (parser in listOf<(String) -> Any>(
      { parseTrendingResponse(it, mediaType) },
      { parseDiscoverResponse(it, mediaType) },
    )) {
      try {
        parser(json)
        fail("Expected TrendingParseException for: ${json.take(80)}")
      } catch (expected: TrendingParseException) {
        assertTrue(!expected.message.isNullOrBlank())
      }
    }
  }

  @Test
  fun `malformed json payloads are rejected with TrendingParseException`() {
    assertParseFails("")
    assertParseFails("   ")
    assertParseFails("not json")
    assertParseFails("<html><body>502 Bad Gateway</body></html>")
    assertParseFails("[]")
    assertParseFails("\"a string\"")
    assertParseFails("{\"results\": []} trailing")
    assertParseFails("{\"page\": 1}")
    assertParseFails("{\"results\": {}}")
    assertParseFails("{\"results\": null}")
    assertParseFails("{\"results\": [ }")
    assertParseFails("{\"results\": [{\"id\": 1,}]}")
    assertParseFails("{\"results\": [{\"id\": 1 \"title\": \"x\"}]}")
    assertParseFails("{\"results\": [{\"id\": 1, \"title\": \"unterminated}]}")
    assertParseFails("{\"results\": [{\"id\": 1, \"title\": \"bad \\u12G4 escape\"}]}")
    assertParseFails("{\"results\": [{\"id\": 1, \"title\": \"bad \\q escape\"}]}")
    assertParseFails("{\"results\": [{\"id\": 01, \"title\": \"leading zero\"}]}")
    assertParseFails("{\"results\": [{\"id\": 1, \"title\": \"raw\nnewline\"}]}")
    assertParseFails("{\"results\": [{\"id\": 1, \"title\": \"x\", \"vote_average\": 1e}]}")
  }

  @Test
  fun `deeply nested json is rejected instead of overflowing the stack`() {
    val json = "{\"results\":" + "[".repeat(200) + "]".repeat(200) + "}"
    assertParseFails(json)
  }

  @Test
  fun `empty results list parses to an empty list`() {
    assertEquals(emptyList<TrendingItem>(), parseTrendingResponse("{\"results\":[]}", MediaType.MOVIE))
    assertEquals(emptyList<TrendingItem>(), parseDiscoverResponse("{\"page\":1,\"results\":[]}", MediaType.TV, TrendingRegion.US))
  }

  @Test
  fun `malformed individual entries are skipped while valid entries survive`() {
    val json = """
      {
        "results": [
          {"id": 1, "title": "Ok"},
          "junk",
          42,
          null,
          {"title": "No id"},
          {"id": "abc", "title": "Bad id"},
          {"id": 0, "title": "Zero id"},
          {"id": 5},
          {"id": 6, "title": "   "},
          {"id": 7, "name": "No title for movies"}
        ]
      }
    """.trimIndent()
    val items = parseTrendingResponse(json, MediaType.MOVIE)
    assertEquals(listOf(1), items.map { it.id })
    assertEquals("Ok", items.single().title)
  }

  @Test
  fun `numeric edge cases are clamped and tolerated`() {
    val json = """
      {
        "results": [
          {"id": 11, "title": "Too high", "vote_average": 12.5, "poster_path": "   "},
          {"id": 12, "title": "Negative", "vote_average": -3, "release_date": "July 2026"},
          {"id": 13, "title": "Missing", "vote_average": null},
          {"id": 14, "title": "Exponent", "vote_average": 8.5e0, "release_date": "2024-01-01"}
        ]
      }
    """.trimIndent()
    val items = parseTrendingResponse(json, MediaType.MOVIE)
    assertEquals(4, items.size)
    assertEquals(10.0, items[0].voteAverage, 0.0)
    assertNull(items[0].posterUrl)
    assertEquals(0.0, items[1].voteAverage, 0.0)
    assertEquals("July 2026", items[1].releaseDate)
    // Non ISO date keeps the raw string but does not invent a year.
    assertNull(items[1].year)
    assertEquals(0.0, items[2].voteAverage, 0.0)
    assertEquals("—", items[2].ratingLabel)
    assertEquals(8.5, items[3].voteAverage, 0.0)
    assertEquals("2024", items[3].year)
  }

  @Test
  fun `parser accepts BOM and pretty whitespace`() {
    val json = "\uFEFF{\n  \"results\" : [\n    { \"id\" : 9, \"title\" : \"Spaced\" }\n  ]\n}\n"
    val items = parseTrendingResponse(json, MediaType.MOVIE)
    assertEquals(9, items.single().id)
    assertEquals("Spaced", items.single().title)
  }

  // ---------------------------------------------------------------------------------------------
  // TmdbUrls
  // ---------------------------------------------------------------------------------------------

  private fun queryOf(url: String): Map<String, String> {
    val raw = url.substringAfter('?', "")
    return raw.split('&').filter { it.isNotEmpty() }.associate { part ->
      val index = part.indexOf('=')
      assertTrue("Malformed query part: $part", index > 0)
      URLDecoder.decode(part.substring(0, index), "UTF-8") to URLDecoder.decode(part.substring(index + 1), "UTF-8")
    }
  }

  @Test
  fun `global movie url targets trending week endpoint`() {
    val url = TmdbUrls.build(TrendingRegion.GLOBAL, MediaType.MOVIE, "test-key")
    assertTrue(url.startsWith("https://api.themoviedb.org/3/trending/movie/week?"))
    assertEquals(
      mapOf(
        "api_key" to "test-key",
        "language" to "en-US",
        "include_adult" to "false",
        "page" to "1",
      ),
      queryOf(url),
    )
  }

  @Test
  fun `global tv url targets trending tv week endpoint`() {
    val url = TmdbUrls.build(TrendingRegion.GLOBAL, MediaType.TV, "test-key")
    assertTrue(url.startsWith("https://api.themoviedb.org/3/trending/tv/week?"))
    assertEquals(setOf("api_key", "language", "include_adult", "page"), queryOf(url).keys)
  }

  @Test
  fun `us discover urls use origin country US and popularity sort`() {
    val expected = mapOf(
      "api_key" to "test-key",
      "with_origin_country" to "US",
      "sort_by" to "popularity.desc",
      "language" to "en-US",
      "include_adult" to "false",
      "page" to "1",
    )
    val movieUrl = TmdbUrls.build(TrendingRegion.US, MediaType.MOVIE, "test-key")
    assertTrue(movieUrl.startsWith("https://api.themoviedb.org/3/discover/movie?"))
    assertEquals(expected, queryOf(movieUrl))

    val tvUrl = TmdbUrls.build(TrendingRegion.US, MediaType.TV, "test-key")
    assertTrue(tvUrl.startsWith("https://api.themoviedb.org/3/discover/tv?"))
    assertEquals(expected, queryOf(tvUrl))
  }

  @Test
  fun `china discover urls use original language zh region CN and zh-CN language`() {
    val expected = mapOf(
      "api_key" to "test-key",
      "with_original_language" to "zh",
      "region" to "CN",
      "sort_by" to "popularity.desc",
      "language" to "zh-CN",
      "include_adult" to "false",
      "page" to "1",
    )
    val movieUrl = TmdbUrls.build(TrendingRegion.CHINA, MediaType.MOVIE, "test-key")
    assertTrue(movieUrl.startsWith("https://api.themoviedb.org/3/discover/movie?"))
    assertEquals(expected, queryOf(movieUrl))

    val tvUrl = TmdbUrls.build(TrendingRegion.CHINA, MediaType.TV, "test-key")
    assertTrue(tvUrl.startsWith("https://api.themoviedb.org/3/discover/tv?"))
    assertEquals(expected, queryOf(tvUrl))
    assertFalse(tvUrl.contains("with_origin_country"))
  }

  @Test
  fun `url builder encodes api key and supports custom pages`() {
    val key = "a b+c/d=e&f"
    val url = TmdbUrls.build(TrendingRegion.GLOBAL, MediaType.MOVIE, "  $key  ", page = 3)
    val query = queryOf(url)
    assertEquals(key, query["api_key"])
    assertEquals("3", query["page"])
    assertEquals(1, url.split("api_key=").size - 1)

    val blankKeyUrl = TmdbUrls.build(TrendingRegion.GLOBAL, MediaType.MOVIE, "   ")
    assertFalse(blankKeyUrl.contains("api_key"))
  }

  @Test(expected = IllegalArgumentException::class)
  fun `url builder rejects non positive pages`() {
    TmdbUrls.build(TrendingRegion.GLOBAL, MediaType.MOVIE, "test-key", page = 0)
  }

  // ---------------------------------------------------------------------------------------------
  // TmdbClient (fake transport + fake clock; no Android classes, no network)
  // ---------------------------------------------------------------------------------------------

  private class FakeTransport(private val responder: (String) -> String) : TmdbHttpTransport {
    val urls = mutableListOf<String>()
    override fun get(url: String): String {
      urls += url
      return responder(url)
    }
  }

  @Test
  fun `blank or missing key returns Unconfigured without touching the network`() = runBlocking<Unit> {
    val transport = FakeTransport { error("network must not be called") }
    val blankKey = TmdbClient(context = null, explicitApiKey = "   ", transport = transport)
    val noKey = TmdbClient(context = null, explicitApiKey = null, transport = transport)

    assertEquals(TrendingResult.Unconfigured, blankKey.fetchTrending(TrendingRegion.GLOBAL, MediaType.MOVIE))
    assertEquals(TrendingResult.Unconfigured, noKey.fetchTrending(TrendingRegion.US, MediaType.TV))
    assertEquals(TrendingResult.Unconfigured, noKey.fetchTrending(TrendingRegion.CHINA, MediaType.MOVIE))
    assertTrue(transport.urls.isEmpty())
  }

  @Test
  fun `success is cached per region and media type until the ttl expires`() = runBlocking<Unit> {
    var now = 1_000_000L
    val transport = FakeTransport { url ->
      when {
        url.contains("/trending/movie/week") -> trendingMoviesJson
        url.contains("/discover/tv") -> discoverTvUsJson
        url.contains("/discover/movie") -> discoverMoviesUsJson
        url.contains("/trending/tv/week") -> trendingTvJson
        else -> error("unexpected url: $url")
      }
    }
    val client = TmdbClient(
      context = null,
      explicitApiKey = "test-key",
      transport = transport,
      nowMs = { now },
      cacheTtlMs = 1_800_000L,
    )

    val first = client.fetchTrending(TrendingRegion.GLOBAL, MediaType.MOVIE)
    assertTrue(first is TrendingResult.Success)
    val firstSuccess = first as TrendingResult.Success
    assertFalse(firstSuccess.fromCache)
    assertEquals(2, firstSuccess.items.size)
    assertEquals(listOf(101, 102), firstSuccess.items.map { it.id })
    assertTrue(transport.urls.single().startsWith("https://api.themoviedb.org/3/trending/movie/week?"))
    assertEquals("test-key", queryOf(transport.urls.single())["api_key"])

    // Within TTL: served from cache, no second request.
    now += 1_799_999L
    val cached = client.fetchTrending(TrendingRegion.GLOBAL, MediaType.MOVIE)
    assertTrue(cached is TrendingResult.Success && cached.fromCache)
    val cachedSuccess = cached as TrendingResult.Success
    assertEquals(firstSuccess.items, cachedSuccess.items)
    assertEquals(1, transport.urls.size)

    // A different (region, mediaType) pair is an independent cache entry.
    val usTv = client.fetchTrending(TrendingRegion.US, MediaType.TV)
    assertTrue(usTv is TrendingResult.Success && !usTv.fromCache)
    val usTvSuccess = usTv as TrendingResult.Success
    assertEquals(listOf(401, 402), usTvSuccess.items.map { it.id })
    assertEquals("US", usTvSuccess.items.first().regionLabel)
    assertEquals(2, transport.urls.size)
    assertTrue(transport.urls.last().startsWith("https://api.themoviedb.org/3/discover/tv?"))
    assertEquals("US", queryOf(transport.urls.last())["with_origin_country"])

    // Same region, other media type still hits the network.
    val globalTv = client.fetchTrending(TrendingRegion.GLOBAL, MediaType.TV)
    assertTrue(globalTv is TrendingResult.Success && !globalTv.fromCache)
    assertEquals(3, transport.urls.size)

    // Age == TTL is expired: refetch.
    now += 1L
    val refreshed = client.fetchTrending(TrendingRegion.GLOBAL, MediaType.MOVIE)
    assertTrue(refreshed is TrendingResult.Success && !refreshed.fromCache)
    assertEquals(4, transport.urls.size)
    assertEquals(2, transport.urls.count { it.contains("/trending/movie/week") })
  }

  @Test
  fun `china discover response is routed to discover and labelled CHINA`() = runBlocking<Unit> {
    val transport = FakeTransport { discoverMoviesChinaJson }
    val client = TmdbClient(context = null, explicitApiKey = "test-key", transport = transport)

    val result = client.fetchTrending(TrendingRegion.CHINA, MediaType.MOVIE)
    assertTrue(result is TrendingResult.Success)
    val success = result as TrendingResult.Success
    assertEquals(1, success.items.size)
    assertEquals("流浪地球3", success.items.single().title)
    assertEquals("CHINA", success.items.single().regionLabel)

    val query = queryOf(transport.urls.single())
    assertTrue(transport.urls.single().startsWith("https://api.themoviedb.org/3/discover/movie?"))
    assertEquals("zh", query["with_original_language"])
    assertEquals("CN", query["region"])
    assertEquals("zh-CN", query["language"])
    assertEquals("popularity.desc", query["sort_by"])
    assertEquals("false", query["include_adult"])
    assertEquals("1", query["page"])
  }

  @Test
  fun `us movie response is routed to movie discover`() = runBlocking<Unit> {
    val transport = FakeTransport { discoverMoviesUsJson }
    val client = TmdbClient(context = null, explicitApiKey = "test-key", transport = transport)

    val result = client.fetchTrending(TrendingRegion.US, MediaType.MOVIE)
    assertTrue(result is TrendingResult.Success)
    val success = result as TrendingResult.Success
    assertEquals(listOf(301, 302), success.items.map { it.id })
    assertTrue(success.items.all { it.regionLabel == "US" })

    val query = queryOf(transport.urls.single())
    assertTrue(transport.urls.single().startsWith("https://api.themoviedb.org/3/discover/movie?"))
    assertEquals("US", query["with_origin_country"])
    assertEquals("popularity.desc", query["sort_by"])
    assertEquals("en-US", query["language"])
    assertEquals("false", query["include_adult"])
    assertEquals("1", query["page"])
  }

  @Test
  fun `network errors map to Failure and are not cached`() = runBlocking<Unit> {
    var calls = 0
    val transport = FakeTransport {
      calls++
      throw IOException("Connection timed out")
    }
    val client = TmdbClient(context = null, explicitApiKey = "test-key", transport = transport)

    val first = client.fetchTrending(TrendingRegion.GLOBAL, MediaType.MOVIE)
    assertEquals(TrendingResult.Failure("Connection timed out"), first)

    val second = client.fetchTrending(TrendingRegion.GLOBAL, MediaType.MOVIE)
    assertTrue(second is TrendingResult.Failure)
    assertEquals(2, calls)
  }

  @Test
  fun `unexpected runtime exceptions from transport map to Failure instead of crashing`() = runBlocking<Unit> {
    val transport = FakeTransport { throw IllegalStateException("boom") }
    val client = TmdbClient(context = null, explicitApiKey = "test-key", transport = transport)
    val result = client.fetchTrending(TrendingRegion.US, MediaType.TV)
    assertEquals(TrendingResult.Failure("boom"), result)
  }

  @Test
  fun `malformed json maps to Failure and is not cached`() = runBlocking<Unit> {
    var calls = 0
    val transport = FakeTransport {
      calls++
      "<html>gateway error</html>"
    }
    val client = TmdbClient(context = null, explicitApiKey = "test-key", transport = transport)

    val result = client.fetchTrending(TrendingRegion.GLOBAL, MediaType.MOVIE)
    assertTrue(result is TrendingResult.Failure)
    val failure = result as TrendingResult.Failure
    assertTrue(failure.message.startsWith("Could not read TMDB response:"))
    assertEquals(1, calls)

    client.fetchTrending(TrendingRegion.GLOBAL, MediaType.MOVIE)
    assertEquals(2, calls)
  }

  @Test
  fun `empty results succeed but are not cached`() = runBlocking<Unit> {
    var calls = 0
    val transport = FakeTransport {
      calls++
      "{\"page\":1,\"results\":[]}"
    }
    val client = TmdbClient(context = null, explicitApiKey = "test-key", transport = transport)

    val first = client.fetchTrending(TrendingRegion.GLOBAL, MediaType.MOVIE)
    assertEquals(TrendingResult.Success(emptyList(), fromCache = false), first)
    val second = client.fetchTrending(TrendingRegion.GLOBAL, MediaType.MOVIE)
    assertEquals(TrendingResult.Success(emptyList(), fromCache = false), second)
    assertEquals(2, calls)
  }

  @Test
  fun `clearCache forces the next fetch to hit the network`() = runBlocking<Unit> {
    val transport = FakeTransport { trendingMoviesJson }
    val client = TmdbClient(context = null, explicitApiKey = "test-key", transport = transport)

    client.fetchTrending(TrendingRegion.GLOBAL, MediaType.MOVIE)
    val cached = client.fetchTrending(TrendingRegion.GLOBAL, MediaType.MOVIE)
    assertTrue(cached is TrendingResult.Success && cached.fromCache)

    client.clearCache()
    val afterClear = client.fetchTrending(TrendingRegion.GLOBAL, MediaType.MOVIE)
    assertTrue(afterClear is TrendingResult.Success && !afterClear.fromCache)
    assertEquals(2, transport.urls.size)
  }

  @Test
  fun `explicit api key trims whitespace and resolves`() {
    val client = TmdbClient(apiKey = "  abc123  ")
    assertEquals("abc123", client.resolveApiKey())
    assertNull(TmdbClient(apiKey = "   ").resolveApiKey())
  }
}
