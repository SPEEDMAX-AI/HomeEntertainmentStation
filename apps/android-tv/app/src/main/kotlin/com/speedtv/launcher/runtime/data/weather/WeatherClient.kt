package com.speedtv.launcher.runtime.data.weather

import android.content.Context
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.io.File
import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL

/** Synchronous GET transport, injectable for unit tests. */
fun interface WeatherHttpTransport {
  @Throws(IOException::class)
  fun get(url: String): String
}

/** Default transport: HttpURLConnection with short TV-friendly timeouts. Call from an IO thread. */
class WeatherUrlConnectionTransport(
  private val connectTimeoutMs: Int = DEFAULT_TIMEOUT_MS,
  private val readTimeoutMs: Int = DEFAULT_TIMEOUT_MS,
) : WeatherHttpTransport {
  override fun get(url: String): String {
    val connection = (URL(url).openConnection() as? HttpURLConnection)
      ?: throw IOException("Unsupported weather URL")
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
      if (code !in 200..299) throw IOException("Weather service returned HTTP $code")
      if (body.isBlank()) throw IOException("Weather service returned an empty response")
      return body
    } finally {
      connection.disconnect()
    }
  }

  companion object {
    const val DEFAULT_TIMEOUT_MS = 7_000
    private const val USER_AGENT = "SpeedTV/1.0 (Android TV)"
  }
}

/** SharedPreferences keys (same "speedtv_settings" file used by other integrations). */
object WeatherSettings {
  const val PREFS_NAME = "speedtv_settings"
  const val CITY_PREF = "weather_city"
  const val LAT_PREF = "weather_lat"
  const val LON_PREF = "weather_lon"
  const val PLACE_PREF = "weather_place"

  /** IP geolocation fallbacks, tried in order. All HTTPS, no API key required. */
  val IP_LOOKUP_URLS = listOf(
    "https://ipwho.is/",
    "https://ipinfo.io/json",
    "https://get.geojs.io/v1/ip/geo.json",
  )
}

/**
 * Self-contained weather client backed by Open-Meteo (no API key).
 *
 * - Location: optional manual override (`weather_lat`/`weather_lon`/`weather_place` or `weather_city`
 *   in "speedtv_settings"), otherwise IP geolocation (ipwho.is -> ipinfo.io -> geojs.io).
 * - Forecast: current conditions + 14 daily entries (exact date, weekday derived, hi/lo, rain
 *   chance, sunrise/sunset, wind, UV) with the location's timezone.
 * - Cache: memory + filesDir/weather_cache.json for [cacheTtlMs] (30 min); [forceRefresh] /
 *   [clearCache] bypass and replace it.
 */
class WeatherClient(
  context: Context? = null,
  private val transport: WeatherHttpTransport = WeatherUrlConnectionTransport(),
  private val nowMs: () -> Long = { System.currentTimeMillis() },
  private val cacheTtlMs: Long = DEFAULT_CACHE_TTL_MS,
  /** Fixed location for tests / previews; skips geolocation lookups entirely. */
  private val explicitLocation: WeatherLocation? = null,
) {
  private val appContext: Context? = context?.applicationContext
  private var memory: WeatherSnapshot? = null

  /** Returns current conditions + 14-day forecast, from cache when fresh unless [forceRefresh]. */
  suspend fun fetchWeather(forceRefresh: Boolean = false): WeatherResult = withContext(Dispatchers.IO) {
    val startedAt = nowMs()
    val locationKey = resolveLocationKey()
    if (!forceRefresh) {
      memory?.takeIf { it.locationKey == locationKey && startedAt - it.fetchedAtMs in 0 until cacheTtlMs }?.let {
        return@withContext WeatherResult.Success(it, fromCache = true)
      }
      readDisk(startedAt, locationKey)?.let {
        memory = it
        return@withContext WeatherResult.Success(it, fromCache = true)
      }
    }
    try {
      val location = resolveLocation()
        ?: return@withContext WeatherResult.Failure(
          "Could not detect the location from this network. Try Refresh, or set weather_city.",
        )
      val json = transport.get(buildForecastUrl(location.latitude, location.longitude, WEATHER_FORECAST_DAYS))
      val snapshot = parseForecast(json, location, startedAt, locationKey)
      memory = snapshot
      writeDisk(snapshot)
      WeatherResult.Success(snapshot, fromCache = false)
    } catch (e: CancellationException) {
      throw e
    } catch (e: WeatherParseException) {
      WeatherResult.Failure("Could not read weather data: ${e.message ?: "malformed response"}")
    } catch (e: Exception) {
      WeatherResult.Failure(e.message?.takeIf { it.isNotBlank() } ?: "Could not reach the weather service")
    }
  }

  /** Drops memory + disk cache so the next fetch hits the network. */
  fun clearCache() {
    memory = null
    runCatching { cacheFile()?.delete() }
  }

  private fun prefs() = runCatching {
    appContext?.getSharedPreferences(WeatherSettings.PREFS_NAME, Context.MODE_PRIVATE)
  }.getOrNull()

  private fun pref(key: String): String? = runCatching { prefs()?.getString(key, null) }.getOrNull()?.trim()?.takeIf { it.isNotEmpty() }

  private fun resolveLocationKey(): String {
    if (explicitLocation != null) return "explicit"
    pref(WeatherSettings.CITY_PREF)?.let { return "city:${it.lowercase()}" }
    val lat = pref(WeatherSettings.LAT_PREF)?.toDoubleOrNull()
    val lon = pref(WeatherSettings.LON_PREF)?.toDoubleOrNull()
    if (lat != null && lon != null) return "geo:$lat,$lon"
    return "ip"
  }

  private fun resolveLocation(): WeatherLocation? {
    explicitLocation?.let { return it }

    // 1. Manual coordinates override (weather_lat + weather_lon, optional weather_place).
    val lat = pref(WeatherSettings.LAT_PREF)?.toDoubleOrNull()
    val lon = pref(WeatherSettings.LON_PREF)?.toDoubleOrNull()
    if (lat != null && lon != null && lat in -90.0..90.0 && lon in -180.0..180.0) {
      val place = pref(WeatherSettings.PLACE_PREF) ?: "Custom location"
      return WeatherLocation(
        city = place,
        region = "",
        country = "",
        latitude = lat,
        longitude = lon,
        timezone = "",
        source = WeatherLocationSource.SETTING,
      )
    }

    // 2. Manual city override via Open-Meteo geocoding.
    pref(WeatherSettings.CITY_PREF)?.let { city ->
      runCatching { transport.get(buildGeocodingUrl(city)) }.getOrNull()
        ?.let { json -> runCatching { parseGeocodingLocation(json) }.getOrNull() }
        ?.let { return it.copy(source = WeatherLocationSource.SETTING) }
    }

    // 3. IP geolocation fallbacks.
    for (url in WeatherSettings.IP_LOOKUP_URLS) {
      val json = runCatching { transport.get(url) }.getOrNull() ?: continue
      val location = runCatching {
        when {
          url.contains("ipwho.is") -> parseIpWhoLocation(json)
          url.contains("ipinfo.io") -> parseIpInfoLocation(json)
          else -> parseGeojsLocation(json)
        }
      }.getOrNull()
      if (location != null) return location
    }
    return null
  }

  private fun cacheFile(): File? = appContext?.filesDir?.let { File(it, CACHE_FILE_NAME) }

  private fun readDisk(nowMs: Long, locationKey: String): WeatherSnapshot? = runCatching {
    val file = cacheFile() ?: return null
    if (!file.isFile) return null
    parseCachedSnapshot(file.readText(), nowMs, cacheTtlMs, locationKey)
  }.getOrNull()

  private fun writeDisk(snapshot: WeatherSnapshot) {
    runCatching {
      val file = cacheFile() ?: return
      file.parentFile?.mkdirs()
      file.writeText(encodeCachedSnapshot(snapshot))
    }
  }

  companion object {
    const val CACHE_FILE_NAME = "weather_cache.json"
    /** Weather stays fresh enough for 30 minutes; the Refresh chip forces a refetch. */
    const val DEFAULT_CACHE_TTL_MS = 30L * 60L * 1000L
  }
}
