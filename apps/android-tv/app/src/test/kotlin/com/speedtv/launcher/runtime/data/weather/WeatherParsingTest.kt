package com.speedtv.launcher.runtime.data.weather

import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.IOException

class WeatherParsingTest {
  private val sanJose = WeatherLocation(
    city = "San Jose",
    region = "California",
    country = "United States",
    latitude = 37.3393854,
    longitude = -121.894959,
    timezone = "America/Los_Angeles",
    source = WeatherLocationSource.IP,
  )

  private fun forecastJson(
    firstDate: String = "2026-12-29",
    days: Int = 14,
    tz: String = "America/Los_Angeles",
    utcOffsetSeconds: Int = -28800,
    currentTime: String = "2026-12-29T19:45",
  ): String {
    val dates = (0 until days).joinToString(",") { i ->
      val day = 29 + i
      val date = if (day <= 31) "2026-12-$day" else "2027-01-${(day - 31).toString().padStart(2, '0')}"
      "\"$date\""
    }
    val codes = (0 until days).joinToString(",") { i -> "${i % 4}" }
    val maxes = (0 until days).joinToString(",") { i -> "${20 - i}" }
    val mins = (0 until days).joinToString(",") { i -> "${10 - i}" }
    val probs = (0 until days).joinToString(",") { i -> "${(i * 5) % 100}" }
    val sums = (0 until days).joinToString(",") { i -> "${i * 0.5}" }
    val sunrises = (0 until days).joinToString(",") { "\"$firstDate" + "T07:15\"" }
    val sunsets = (0 until days).joinToString(",") { "\"$firstDate" + "T17:05\"" }
    val winds = (0 until days).joinToString(",") { i -> "${5 + i}" }
    val uvs = (0 until days).joinToString(",") { i -> "${i % 8}" }
    return """
      {"latitude":37.34,"longitude":-121.89,"utc_offset_seconds":$utcOffsetSeconds,"timezone":"$tz",
       "current":{"time":"$currentTime","interval":900,"temperature_2m":11.4,"relative_humidity_2m":72,
         "apparent_temperature":10.1,"is_day":1,"precipitation":0.0,"weather_code":2,"wind_speed_10m":4.7},
       "daily":{"time":[$dates],"weather_code":[$codes],"temperature_2m_max":[$maxes],
         "temperature_2m_min":[$mins],"precipitation_probability_max":[$probs],"precipitation_sum":[$sums],
         "sunrise":[$sunrises],"sunset":[$sunsets],"wind_speed_10m_max":[$winds],"uv_index_max":[$uvs]}}
    """.trimIndent()
  }

  @Test
  fun `parseForecast reads current conditions and fourteen days`() {
    val snapshot = parseForecast(forecastJson(), sanJose, fetchedAtMs = 1234L, locationKey = "ip")
    assertEquals(11.4, snapshot.current.temperatureC, 0.001)
    assertEquals(10.1, snapshot.current.apparentC, 0.001)
    assertEquals(72, snapshot.current.humidityPercent)
    assertEquals(2, snapshot.current.weatherCode)
    assertTrue(snapshot.current.isDay)
    assertEquals(4.7, snapshot.current.windSpeedKmh, 0.001)
    assertEquals("2026-12-29T19:45", snapshot.current.time)
    assertEquals(14, snapshot.days.size)
    assertEquals("2026-12-29", snapshot.days.first().date)
    assertEquals(20.0, snapshot.days.first().maxC, 0.001)
    assertEquals(10.0, snapshot.days.first().minC, 0.001)
    assertEquals(0, snapshot.days.first().precipitationProbability)
    assertEquals("2026-12-29T07:15", snapshot.days.first().sunrise)
    assertEquals("America/Los_Angeles", snapshot.timezone)
    assertEquals(-28800, snapshot.utcOffsetSeconds)
    assertEquals(1234L, snapshot.fetchedAtMs)
    assertEquals("ip", snapshot.locationKey)
    assertEquals("San Jose", snapshot.location.city)
  }

  @Test
  fun `parseForecast caps at fourteen days and tolerates missing optional arrays`() {
    val json = """
      {"utc_offset_seconds":28800,"timezone":"Asia/Shanghai",
       "current":{"time":"2026-12-30T11:00","temperature_2m":10.9,"weather_code":3},
       "daily":{"time":["2026-12-30","2026-12-31"],"weather_code":[3,61],
         "temperature_2m_max":[14.2,13.0],"temperature_2m_min":[4.1,6.5]}}
    """.trimIndent()
    val snapshot = parseForecast(json, sanJose.copy(timezone = "Asia/Shanghai"), fetchedAtMs = 1L)
    assertEquals(2, snapshot.days.size)
    assertNull(snapshot.days[0].precipitationProbability)
    assertNull(snapshot.days[0].sunrise)
    assertNull(snapshot.days[0].uvIndexMax)
    assertEquals(10.9, snapshot.current.temperatureC, 0.001)
    // Missing optional current fields fall back safely.
    assertEquals(10.9, snapshot.current.apparentC, 0.001)
    assertTrue(snapshot.current.isDay)
    assertEquals(0, snapshot.current.humidityPercent)

    val capped = parseForecast(forecastJson(days = 20), sanJose, fetchedAtMs = 1L)
    assertEquals(WEATHER_FORECAST_DAYS, capped.days.size)
    assertEquals("2027-01-11", capped.days.last().date)
  }

  @Test
  fun `parseForecast rejects malformed or empty payloads`() {
    val failures = listOf(
      "not json",
      """{"daily":{"time":["2026-12-30"]}}""",
      """{"current":{"temperature_2m":1.0},"daily":{"time":["2026-12-30"]}}""",
      """{"current":{"time":"2026-12-30T11:00","temperature_2m":1.0},"daily":{"time":[]}}""",
      """{"current":{"time":"2026-12-30T11:00","temperature_2m":1.0},"daily":{"time":["2026-12-30"],"temperature_2m_max":[null],"temperature_2m_min":[null]}}""",
    )
    failures.forEach { json ->
      val threw = try {
        parseForecast(json, sanJose, fetchedAtMs = 1L)
        false
      } catch (e: WeatherParseException) {
        true
      }
      assertTrue("expected WeatherParseException for: $json", threw)
    }
  }

  @Test
  fun `geolocation payloads map to locations`() {
    val who = parseIpWhoLocation(
      """{"success":true,"city":"San Jose","region":"California","country":"United States","latitude":37.339,"longitude":-121.894,"timezone":{"id":"America/Los_Angeles"}}""",
    )
    assertNotNull(who)
    assertEquals("San Jose, California, United States", who!!.placeLabel)
    assertEquals("America/Los_Angeles", who.timezone)
    assertEquals(WeatherLocationSource.IP, who.source)
    assertNull(parseIpWhoLocation("""{"success":false,"message":"Reserved range"}"""))

    val info = parseIpInfoLocation("""{"city":"Austin","region":"Texas","country":"US","loc":"30.27,-97.74","timezone":"America/Chicago"}""")
    assertNotNull(info)
    assertEquals(30.27, info!!.latitude, 0.001)
    assertEquals(-97.74, info.longitude, 0.001)
    assertEquals("Austin, Texas, US", info.placeLabel)

    val geojs = parseGeojsLocation("""{"city":"Tokyo","region":"Tokyo","country":"Japan","latitude":"35.68","longitude":"139.69","timezone":"Asia/Tokyo"}""")
    assertNotNull(geojs)
    assertEquals(35.68, geojs!!.latitude, 0.001)
    assertEquals(139.69, geojs.longitude, 0.001)
    assertEquals("Tokyo, Japan", geojs.placeLabel)

    val geocode = parseGeocodingLocation("""{"results":[{"name":"Shanghai","admin1":"Shanghai","country":"China","latitude":31.22,"longitude":121.46,"timezone":"Asia/Shanghai"}]}""")
    assertNotNull(geocode)
    assertEquals("Shanghai, China", geocode!!.placeLabel)
    assertEquals(WeatherLocationSource.SETTING, geocode.source)
    assertNull(parseGeocodingLocation("""{"results":[]}"""))
  }

  @Test
  fun `condition codes produce labels and day night glyphs`() {
    assertEquals("Clear sky", weatherCondition(0).label)
    assertEquals("🌙", weatherCondition(0).emojiFor(isDay = false))
    assertEquals("☀️", weatherCondition(0).emojiFor(isDay = true))
    assertEquals("Partly cloudy", weatherCondition(2).label)
    assertEquals("Fog", weatherCondition(48).label)
    assertEquals("Heavy rain", weatherCondition(65).label)
    assertEquals("Snow", weatherCondition(73).label)
    assertEquals("Thunderstorm", weatherCondition(95).label)
    assertEquals("Unknown", weatherCondition(1234).label)
  }

  @Test
  fun `date time and coordinate formatting`() {
    assertEquals("TUESDAY", formatWeekdayLong("2026-12-29"))
    assertEquals("TUE", formatWeekdayShort("2026-12-29"))
    assertEquals("29 DEC 2026", formatDateExact("2026-12-29"))
    assertEquals("TUESDAY, 29 DECEMBER 2026", formatDateLong("2026-12-29"))
    assertEquals("19:45", formatLocalTime("2026-12-29T19:45"))
    assertEquals("29 DEC 2026 · 19:45", formatDateTime("2026-12-29T19:45"))
    assertEquals("", formatDateExact("bogus"))
    assertEquals("UTC+08:00", formatUtcOffset(28800))
    assertEquals("UTC-08:00", formatUtcOffset(-28800))
    assertEquals("UTC+05:30", formatUtcOffset(19800))
    assertEquals("37.339°N, 121.895°W", formatCoordinates(37.3393854, -121.894959))
    assertEquals("33.869°S, 151.209°E", formatCoordinates(-33.8688, 151.2093))
    assertEquals("12°", formatTempC(12.4))
    assertEquals("-3°", formatTempC(-2.6))
  }

  @Test
  fun `urls are metric and timezone aware`() {
    val url = buildForecastUrl(37.3393854, -121.894959)
    assertTrue(url.startsWith("https://api.open-meteo.com/v1/forecast?"))
    assertTrue(url.contains("latitude=37.3394"))
    assertTrue(url.contains("longitude=-121.8950"))
    assertTrue(url.contains("forecast_days=14"))
    assertTrue(url.contains("timezone=auto"))
    assertTrue(url.contains("temperature_2m_max"))
    assertTrue(url.contains("sunrise"))
    assertTrue(url.contains("precipitation_probability_max"))
    assertFalse(url.contains("fahrenheit"))
    val geo = buildGeocodingUrl("New York")
    assertTrue(geo.contains("name=New%20York"))
    assertTrue(geo.contains("count=1"))
  }

  @Test
  fun `cache codec round trips and enforces ttl and location key`() {
    val snapshot = parseForecast(forecastJson(), sanJose, fetchedAtMs = 10_000L, locationKey = "ip")
    val encoded = encodeCachedSnapshot(snapshot)
    val decoded = parseCachedSnapshot(encoded, nowMs = 10_000L + 60_000L, ttlMs = 3_600_000L, expectedLocationKey = "ip")
    assertNotNull(decoded)
    val decodedLoc = decoded!!.location
    assertEquals(snapshot.location.city, decodedLoc.city)
    assertEquals(snapshot.location.region, decodedLoc.region)
    assertEquals(snapshot.location.country, decodedLoc.country)
    assertEquals(snapshot.location.latitude, decodedLoc.latitude, 1e-4)
    assertEquals(snapshot.location.longitude, decodedLoc.longitude, 1e-4)
    assertEquals(snapshot.location.timezone, decodedLoc.timezone)
    assertEquals(snapshot.location.source, decodedLoc.source)
    assertEquals(snapshot.current, decoded.current)
    assertEquals(snapshot.days.size, decoded.days.size)
    snapshot.days.zip(decoded.days).forEach { (a, b) ->
      assertEquals(a.date, b.date)
      assertEquals(a.weatherCode, b.weatherCode)
      assertEquals(a.maxC, b.maxC, 1e-4)
      assertEquals(a.minC, b.minC, 1e-4)
      assertEquals(a.precipitationProbability, b.precipitationProbability)
      assertEquals(a.precipitationSumMm ?: 0.0, b.precipitationSumMm ?: 0.0, 1e-4)
      assertEquals(a.sunrise, b.sunrise)
      assertEquals(a.sunset, b.sunset)
      assertEquals(a.windMaxKmh ?: 0.0, b.windMaxKmh ?: 0.0, 1e-4)
      assertEquals(a.uvIndexMax ?: 0.0, b.uvIndexMax ?: 0.0, 1e-4)
    }
    assertEquals(snapshot.timezone, decoded.timezone)
    assertEquals(snapshot.utcOffsetSeconds, decoded.utcOffsetSeconds)
    assertEquals(snapshot.fetchedAtMs, decoded.fetchedAtMs)
    assertEquals("ip", decoded.locationKey)

    // TTL: exactly at boundary / past expiry is rejected; wrong location key is rejected.
    assertNotNull(parseCachedSnapshot(encoded, nowMs = 10_000L + 3_600_000L - 1, ttlMs = 3_600_000L, expectedLocationKey = "ip"))
    assertNull(parseCachedSnapshot(encoded, nowMs = 10_000L + 3_600_000L, ttlMs = 3_600_000L, expectedLocationKey = "ip"))
    assertNull(parseCachedSnapshot(encoded, nowMs = 10_000L + 3_700_000L, ttlMs = 3_600_000L, expectedLocationKey = "ip"))
    assertNull(parseCachedSnapshot(encoded, nowMs = 10_000L + 60_000L, ttlMs = 3_600_000L, expectedLocationKey = "city:shanghai"))
    assertNull(parseCachedSnapshot("not json", nowMs = 10_000L, ttlMs = 3_600_000L, expectedLocationKey = "ip"))
  }

  @Test
  fun `client uses cache within ttl and force refresh bypasses it`() = runBlocking {
    var now = 1_000_000L
    var calls = 0
    val transport = WeatherHttpTransport { url ->
      calls += 1
      when {
        url.startsWith(OPEN_METEO_FORECAST_BASE) -> forecastJson()
        else -> throw IOException("unexpected url $url")
      }
    }
    val client = WeatherClient(
      context = null,
      transport = transport,
      nowMs = { now },
      cacheTtlMs = 1_000L,
      explicitLocation = sanJose,
    )
    val first = client.fetchWeather() as WeatherResult.Success
    assertFalse(first.fromCache)
    assertEquals(1, calls)
    assertEquals(14, first.snapshot.days.size)

    now += 500L
    val cached = client.fetchWeather() as WeatherResult.Success
    assertTrue(cached.fromCache)
    assertEquals(1, calls)

    now += 600L // expired
    val expired = client.fetchWeather() as WeatherResult.Success
    assertFalse(expired.fromCache)
    assertEquals(2, calls)

    now += 100L
    val forced = client.fetchWeather(forceRefresh = true) as WeatherResult.Success
    assertFalse(forced.fromCache)
    assertEquals(3, calls)
  }

  @Test
  fun `client maps geolocation and forecast failures to Failure`() = runBlocking {
    val geoFailure = WeatherClient(
      context = null,
      transport = WeatherHttpTransport { throw IOException("offline") },
      explicitLocation = null,
      nowMs = { 1L },
    )
    // No prefs + no reachable IP providers -> geolocation failure (not a crash).
    val geoResult = geoFailure.fetchWeather()
    assertTrue(geoResult is WeatherResult.Failure)

    val forecastFailure = WeatherClient(
      context = null,
      transport = WeatherHttpTransport { url ->
        if (url.startsWith(OPEN_METEO_FORECAST_BASE)) throw IOException("HTTP 503") else throw IOException("no")
      },
      explicitLocation = sanJose,
      nowMs = { 1L },
    )
    val result = forecastFailure.fetchWeather()
    assertTrue(result is WeatherResult.Failure)
    assertEquals("HTTP 503", (result as WeatherResult.Failure).message)

    val malformed = WeatherClient(
      context = null,
      transport = WeatherHttpTransport { "not json" },
      explicitLocation = sanJose,
      nowMs = { 1L },
    )
    assertTrue(malformed.fetchWeather() is WeatherResult.Failure)
  }
}
