package com.speedtv.launcher.runtime.data.trending

import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.IOException

class TrendingDetailsTest {
  private val movieItem = TrendingItem(
    id = 603,
    title = "The Matrix",
    overview = "Fallback overview",
    posterUrl = "https://image.tmdb.org/t/p/w500/poster.jpg",
    backdropUrl = null,
    releaseDate = "1999-03-30",
    year = "1999",
    voteAverage = 8.2,
    mediaType = MediaType.MOVIE,
    regionLabel = "GLOBAL",
  )

  private val movieJson = """
    {"id":603,"title":"The Matrix","tagline":"Welcome to the Real World.","overview":"A hacker learns the truth.",
     "release_date":"1999-03-30","vote_average":8.2,"vote_count":26000,"runtime":136,"status":"Released",
     "poster_path":"/matrix.jpg","backdrop_path":"/matrix-bg.jpg",
     "genres":[{"id":28,"name":"Action"},{"id":878,"name":"Science Fiction"}],
     "production_countries":[{"iso_3166_1":"US","name":"United States of America"}],
     "credits":{"cast":[{"name":"Keanu Reeves","character":"Neo"},{"name":"Laurence Fishburne","character":"Morpheus"},
       {"name":"Carrie-Anne Moss","character":"Trinity"}]}}
  """.trimIndent()

  private val tvJson = """
    {"id":1396,"name":"Breaking Bad","first_air_date":"2008-01-20","vote_average":8.9,"vote_count":14000,
     "episode_run_time":[47],"number_of_seasons":5,"number_of_episodes":62,"status":"Ended",
     "genres":[{"id":18,"name":"Drama"}],"credits":{"cast":[{"name":"Bryan Cranston"}]}}
  """.trimIndent()

  @Test
  fun `url targets movie or tv endpoint with credits appended`() {
    val movieUrl = buildDetailsUrl(MediaType.MOVIE, 603, " key ")
    assertEquals(
      "https://api.themoviedb.org/3/movie/603?api_key=key&append_to_response=credits&language=en-US",
      movieUrl,
    )
    val tvUrl = buildDetailsUrl(MediaType.TV, 1396, "key")
    assertTrue(tvUrl.startsWith("https://api.themoviedb.org/3/tv/1396?"))
    assertTrue(tvUrl.contains("append_to_response=credits"))
  }

  @Test
  fun `parses movie details with genres cast runtime and countries`() {
    val details = parseDetailsResponse(movieJson, MediaType.MOVIE, movieItem)
    assertEquals(603, details.id)
    assertEquals("The Matrix", details.title)
    assertEquals("Welcome to the Real World.", details.tagline)
    assertEquals("1999-03-30", details.releaseDate)
    assertEquals("1999", details.year)
    assertEquals("8.2", details.ratingLabel)
    assertEquals(26000, details.voteCount)
    assertEquals("2h 16m", details.runtimeLabel)
    assertEquals("Released", details.status)
    assertEquals(listOf("Action", "Science Fiction"), details.genres)
    assertEquals(3, details.cast.size)
    assertEquals("Keanu Reeves", details.cast[0].name)
    assertEquals("Neo", details.cast[0].character)
    assertEquals("https://image.tmdb.org/t/p/w500/matrix.jpg", details.posterUrl)
    assertEquals("https://image.tmdb.org/t/p/w780/matrix-bg.jpg", details.backdropUrl)
    assertEquals(listOf("United States of America"), details.countries)
    assertNull(details.seasonsLabel)
  }

  @Test
  fun `parses tv details with seasons episodes and episode runtime`() {
    val tvItem = movieItem.copy(id = 1396, title = "Breaking Bad", mediaType = MediaType.TV)
    val details = parseDetailsResponse(tvJson, MediaType.TV, tvItem)
    assertEquals("Breaking Bad", details.title)
    assertEquals("47m / episode", details.runtimeLabel)
    assertEquals("5 SEASONS · 62 EPISODES", details.seasonsLabel)
    assertEquals("Bryan Cranston", details.cast.single().name)
    assertNull(details.cast.single().character)
    assertEquals("2008", details.year)
  }

  @Test
  fun `falls back to item fields when optional detail fields are missing`() {
    val minimal = """{"id":603,"genres":[],"credits":{"cast":[]}}"""
    val details = parseDetailsResponse(minimal, MediaType.MOVIE, movieItem)
    assertEquals("The Matrix", details.title)
    assertEquals("Fallback overview", details.overview)
    assertEquals(movieItem.posterUrl, details.posterUrl)
    assertEquals(8.2, details.voteAverage, 0.001)
    assertTrue(details.genres.isEmpty())
    assertTrue(details.cast.isEmpty())

    val threw = try {
      parseDetailsResponse("""{"title":"No id"}""", MediaType.MOVIE, null)
      false
    } catch (e: TrendingParseException) {
      true
    }
    assertTrue(threw)
  }

  @Test
  fun `loader caches successful details and maps failures`() = runBlocking {
    var calls = 0
    val loader = TrendingDetailsLoader(
      transport = TmdbHttpTransport { url ->
        calls += 1
        if (url.contains("/movie/603")) movieJson else throw IOException("TMDB down")
      },
      apiKeyProvider = { "key" },
    )
    val first = loader.load(movieItem) as TrendingDetailsResult.Success
    assertFalse(first.fromCache)
    assertEquals(1, calls)
    val second = loader.load(movieItem) as TrendingDetailsResult.Success
    assertTrue(second.fromCache)
    assertEquals(1, calls)
    assertEquals("The Matrix", second.details.title)

    val failing = loader.load(movieItem.copy(id = 999, mediaType = MediaType.MOVIE)) as TrendingDetailsResult.Failure
    assertEquals("TMDB down", failing.message)

    val noKey = TrendingDetailsLoader(
      transport = TmdbHttpTransport { throw AssertionError("must not call network") },
      apiKeyProvider = { null },
    ).load(movieItem)
    assertNotNull(noKey)
    assertTrue(noKey is TrendingDetailsResult.Failure)
  }
}
