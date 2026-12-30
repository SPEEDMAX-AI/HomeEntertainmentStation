package com.speedtv.launcher.runtime.data.weather

import com.speedtv.launcher.runtime.data.trending.TmdbJson
import java.net.URLEncoder
import java.util.Locale

/** Thrown when a weather / geolocation payload cannot be understood. */
class WeatherParseException(message: String) : Exception(message)

const val WEATHER_FORECAST_DAYS = 14
const val OPEN_METEO_FORECAST_BASE = "https://api.open-meteo.com/v1/forecast"
const val OPEN_METEO_GEOCODING_BASE = "https://geocoding-api.open-meteo.com/v1/search"

/** Open-Meteo 14-day forecast URL (current conditions + daily summary), metric units. */
fun buildForecastUrl(latitude: Double, longitude: Double, forecastDays: Int = WEATHER_FORECAST_DAYS): String {
  val lat = String.format(Locale.US, "%.4f", latitude)
  val lon = String.format(Locale.US, "%.4f", longitude)
  val current = "temperature_2m,relative_humidity_2m,apparent_temperature,is_day,precipitation,weather_code,wind_speed_10m"
  val daily = "weather_code,temperature_2m_max,temperature_2m_min,precipitation_probability_max," +
    "precipitation_sum,sunrise,sunset,wind_speed_10m_max,uv_index_max"
  return "$OPEN_METEO_FORECAST_BASE?latitude=$lat&longitude=$lon&current=$current&daily=$daily" +
    "&timezone=auto&forecast_days=$forecastDays"
}

/** Open-Meteo geocoding URL for a city name (used when a manual weather_city override is set). */
fun buildGeocodingUrl(city: String): String {
  val encoded = URLEncoder.encode(city.trim(), "UTF-8").replace("+", "%20")
  return "$OPEN_METEO_GEOCODING_BASE?name=$encoded&count=1&language=en&format=json"
}

// ---------------------------------------------------------------------------------------------
// Parsing helpers
// ---------------------------------------------------------------------------------------------

private fun Any?.asMap(): Map<String, Any?>? = this as? Map<String, Any?>

private fun Any?.asList(): List<*>? = this as? List<*>

private fun Map<String, Any?>.str(key: String): String? =
  (this[key] as? String)?.trim()?.takeIf { it.isNotEmpty() }

private fun Map<String, Any?>.num(key: String): Double? = when (val value = this[key]) {
  is Number -> value.toDouble().takeIf { it.isFinite() }
  is String -> value.toDoubleOrNull()?.takeIf { it.isFinite() }
  else -> null
}

private fun Map<String, Any?>.int(key: String): Int? = num(key)?.toInt()

private fun Any?.anyDoubleOrNull(): Double? = when (this) {
  is Number -> toDouble().takeIf { it.isFinite() }
  is String -> this.trim().toDoubleOrNull()?.takeIf { it.isFinite() }
  else -> null
}

private fun Any?.anyIntOrNull(): Int? = anyDoubleOrNull()?.toInt()

private fun parseRoot(json: String): Map<String, Any?> = try {
  TmdbJson.parseObject(json)
} catch (e: Exception) {
  throw WeatherParseException("Malformed JSON: ${e.message ?: "parse error"}")
}

// ---------------------------------------------------------------------------------------------
// Geolocation providers
// ---------------------------------------------------------------------------------------------

/** ipwho.is payload: {success, city, region, country, latitude, longitude, timezone:{id}}. */
fun parseIpWhoLocation(json: String): WeatherLocation? {
  val root = parseRoot(json)
  if (root["success"] == false) return null
  val lat = root.num("latitude") ?: return null
  val lon = root.num("longitude") ?: return null
  val tz = root["timezone"].asMap()?.str("id").orEmpty()
  return WeatherLocation(
    city = root.str("city") ?: root.str("region") ?: root.str("country") ?: "Unknown",
    region = root.str("region").orEmpty(),
    country = root.str("country").orEmpty(),
    latitude = lat,
    longitude = lon,
    timezone = tz,
    source = WeatherLocationSource.IP,
  )
}

/** ipinfo.io payload: {city, region, country, loc:"lat,lon", timezone}. */
fun parseIpInfoLocation(json: String): WeatherLocation? {
  val root = parseRoot(json)
  val loc = root.str("loc")?.split(',') ?: return null
  if (loc.size != 2) return null
  val lat = loc[0].trim().toDoubleOrNull() ?: return null
  val lon = loc[1].trim().toDoubleOrNull() ?: return null
  return WeatherLocation(
    city = root.str("city") ?: root.str("region") ?: root.str("country") ?: "Unknown",
    region = root.str("region").orEmpty(),
    country = root.str("country").orEmpty(),
    latitude = lat,
    longitude = lon,
    timezone = root.str("timezone").orEmpty(),
    source = WeatherLocationSource.IP,
  )
}

/** geojs.io payload: {city, region, country, latitude:"37.33", longitude:"-121.89", timezone}. */
fun parseGeojsLocation(json: String): WeatherLocation? {
  val root = parseRoot(json)
  val lat = root.num("latitude") ?: return null
  val lon = root.num("longitude") ?: return null
  return WeatherLocation(
    city = root.str("city") ?: root.str("region") ?: root.str("country") ?: "Unknown",
    region = root.str("region").orEmpty(),
    country = root.str("country").orEmpty(),
    latitude = lat,
    longitude = lon,
    timezone = root.str("timezone").orEmpty(),
    source = WeatherLocationSource.IP,
  )
}

/** Open-Meteo geocoding payload: {results:[{name, admin1, country, latitude, longitude, timezone}]}. */
fun parseGeocodingLocation(json: String): WeatherLocation? {
  val results = parseRoot(json)["results"].asList() ?: return null
  val first = results.firstOrNull().asMap() ?: return null
  val lat = first.num("latitude") ?: return null
  val lon = first.num("longitude") ?: return null
  return WeatherLocation(
    city = first.str("name") ?: "Unknown",
    region = first.str("admin1").orEmpty(),
    country = first.str("country").orEmpty(),
    latitude = lat,
    longitude = lon,
    timezone = first.str("timezone").orEmpty(),
    source = WeatherLocationSource.SETTING,
  )
}

// ---------------------------------------------------------------------------------------------
// Forecast
// ---------------------------------------------------------------------------------------------

/** Parses an Open-Meteo forecast payload into a [WeatherSnapshot] (up to 14 days). */
fun parseForecast(
  json: String,
  location: WeatherLocation,
  fetchedAtMs: Long,
  locationKey: String = "ip",
): WeatherSnapshot {
  val root = parseRoot(json)
  val currentRaw = root["current"].asMap()
    ?: throw WeatherParseException("Forecast is missing current conditions")
  val currentTime = currentRaw.str("time")
    ?: throw WeatherParseException("Current conditions are missing the observation time")
  val temperature = currentRaw.num("temperature_2m")
    ?: throw WeatherParseException("Current conditions are missing the temperature")
  val current = WeatherCurrent(
    time = currentTime,
    temperatureC = temperature,
    apparentC = currentRaw.num("apparent_temperature") ?: temperature,
    humidityPercent = (currentRaw.num("relative_humidity_2m") ?: 0.0).toInt().coerceIn(0, 100),
    weatherCode = currentRaw.int("weather_code") ?: 0,
    isDay = (currentRaw.num("is_day") ?: 1.0) >= 0.5,
    precipitationMm = currentRaw.num("precipitation") ?: 0.0,
    windSpeedKmh = currentRaw.num("wind_speed_10m") ?: 0.0,
  )

  val daily = root["daily"].asMap()
    ?: throw WeatherParseException("Forecast is missing daily data")
  val dates = daily["time"].asList()?.mapNotNull { it as? String }.orEmpty()
  if (dates.isEmpty()) throw WeatherParseException("Forecast has no daily dates")

  fun series(name: String): List<*> = daily[name].asList().orEmpty()
  val codes = series("weather_code")
  val maxTemps = series("temperature_2m_max")
  val minTemps = series("temperature_2m_min")
  val rainChance = series("precipitation_probability_max")
  val rainSum = series("precipitation_sum")
  val sunrises = series("sunrise")
  val sunsets = series("sunset")
  val windMax = series("wind_speed_10m_max")
  val uvMax = series("uv_index_max")

  val days = ArrayList<WeatherDay>(WEATHER_FORECAST_DAYS)
  for (i in dates.indices) {
    if (days.size >= WEATHER_FORECAST_DAYS) break
    val max = maxTemps.getOrNull(i).anyDoubleOrNull() ?: continue
    val min = minTemps.getOrNull(i).anyDoubleOrNull() ?: continue
    days += WeatherDay(
      date = dates[i].take(10),
      weatherCode = codes.getOrNull(i).anyIntOrNull() ?: 0,
      maxC = max,
      minC = min,
      precipitationProbability = rainChance.getOrNull(i).anyDoubleOrNull()?.toInt()?.coerceIn(0, 100),
      precipitationSumMm = rainSum.getOrNull(i).anyDoubleOrNull(),
      sunrise = (sunrises.getOrNull(i) as? String)?.takeIf { it.isNotBlank() },
      sunset = (sunsets.getOrNull(i) as? String)?.takeIf { it.isNotBlank() },
      windMaxKmh = windMax.getOrNull(i).anyDoubleOrNull(),
      uvIndexMax = uvMax.getOrNull(i).anyDoubleOrNull(),
    )
  }
  if (days.isEmpty()) throw WeatherParseException("Forecast daily values were unreadable")

  return WeatherSnapshot(
    location = location,
    current = current,
    days = days,
    timezone = root.str("timezone") ?: location.timezone,
    utcOffsetSeconds = root.int("utc_offset_seconds") ?: 0,
    fetchedAtMs = fetchedAtMs,
    locationKey = locationKey,
  )
}

// ---------------------------------------------------------------------------------------------
// Disk-cache codec (pure Kotlin so round-trips are unit tested without Android)
// ---------------------------------------------------------------------------------------------

private fun jsonQuote(value: String?): String {
  if (value == null) return "null"
  val out = StringBuilder(value.length + 2).append('"')
  for (c in value) {
    when (c) {
      '"' -> out.append("\\\"")
      '\\' -> out.append("\\\\")
      '\n' -> out.append("\\n")
      '\r' -> out.append("\\r")
      '\t' -> out.append("\\t")
      else -> if (c < ' ') out.append(String.format(Locale.US, "\\u%04x", c.code)) else out.append(c)
    }
  }
  return out.append('"').toString()
}

private fun jsonNumber(value: Double): String =
  if (!value.isFinite()) "null" else if (value == Math.rint(value) && Math.abs(value) < 1e15) {
    value.toLong().toString()
  } else {
    String.format(Locale.US, "%.4f", value)
  }

private fun jsonNumber(value: Int?): String = value?.toString() ?: "null"
private fun jsonNumber(value: Double?): String = value?.let { jsonNumber(it) } ?: "null"

/** Serializes a snapshot to the compact JSON stored in filesDir/weather_cache.json. */
fun encodeCachedSnapshot(snapshot: WeatherSnapshot): String {
  val sb = StringBuilder(2048)
  val loc = snapshot.location
  sb.append("{\"location\":{")
  sb.append("\"city\":").append(jsonQuote(loc.city)).append(',')
  sb.append("\"region\":").append(jsonQuote(loc.region)).append(',')
  sb.append("\"country\":").append(jsonQuote(loc.country)).append(',')
  sb.append("\"latitude\":").append(jsonNumber(loc.latitude)).append(',')
  sb.append("\"longitude\":").append(jsonNumber(loc.longitude)).append(',')
  sb.append("\"timezone\":").append(jsonQuote(loc.timezone)).append(',')
  sb.append("\"source\":").append(jsonQuote(loc.source.name)).append("},")
  val cur = snapshot.current
  sb.append("\"current\":{")
  sb.append("\"time\":").append(jsonQuote(cur.time)).append(',')
  sb.append("\"temperatureC\":").append(jsonNumber(cur.temperatureC)).append(',')
  sb.append("\"apparentC\":").append(jsonNumber(cur.apparentC)).append(',')
  sb.append("\"humidityPercent\":").append(cur.humidityPercent).append(',')
  sb.append("\"weatherCode\":").append(cur.weatherCode).append(',')
  sb.append("\"isDay\":").append(cur.isDay).append(',')
  sb.append("\"precipitationMm\":").append(jsonNumber(cur.precipitationMm)).append(',')
  sb.append("\"windSpeedKmh\":").append(jsonNumber(cur.windSpeedKmh)).append("},")
  sb.append("\"days\":[")
  snapshot.days.forEachIndexed { index, day ->
    if (index > 0) sb.append(',')
    sb.append('{')
    sb.append("\"date\":").append(jsonQuote(day.date)).append(',')
    sb.append("\"weatherCode\":").append(day.weatherCode).append(',')
    sb.append("\"maxC\":").append(jsonNumber(day.maxC)).append(',')
    sb.append("\"minC\":").append(jsonNumber(day.minC)).append(',')
    sb.append("\"precipitationProbability\":").append(jsonNumber(day.precipitationProbability)).append(',')
    sb.append("\"precipitationSumMm\":").append(jsonNumber(day.precipitationSumMm)).append(',')
    sb.append("\"sunrise\":").append(jsonQuote(day.sunrise)).append(',')
    sb.append("\"sunset\":").append(jsonQuote(day.sunset)).append(',')
    sb.append("\"windMaxKmh\":").append(jsonNumber(day.windMaxKmh)).append(',')
    sb.append("\"uvIndexMax\":").append(jsonNumber(day.uvIndexMax))
    sb.append('}')
  }
  sb.append("],")
  sb.append("\"timezone\":").append(jsonQuote(snapshot.timezone)).append(',')
  sb.append("\"utcOffsetSeconds\":").append(snapshot.utcOffsetSeconds).append(',')
  sb.append("\"fetchedAtMs\":").append(snapshot.fetchedAtMs).append(',')
  sb.append("\"locationKey\":").append(jsonQuote(snapshot.locationKey))
  sb.append('}')
  return sb.toString()
}

/**
 * Parses a cached snapshot; returns null when malformed, expired (age outside 0 until [ttlMs])
 * or fetched for a different location key.
 */
fun parseCachedSnapshot(
  json: String,
  nowMs: Long,
  ttlMs: Long,
  expectedLocationKey: String,
): WeatherSnapshot? = runCatching {
  val root = TmdbJson.parseObject(json)
  val locRaw = root["location"].asMap() ?: return null
  val curRaw = root["current"].asMap() ?: return null
  val locationKey = root.str("locationKey") ?: "ip"
  if (locationKey != expectedLocationKey) return null
  val fetchedAt = root.num("fetchedAtMs")?.toLong() ?: return null
  if (nowMs - fetchedAt !in 0 until ttlMs) return null

  val source = runCatching { WeatherLocationSource.valueOf(locRaw.str("source") ?: "IP") }
    .getOrDefault(WeatherLocationSource.IP)
  val location = WeatherLocation(
    city = locRaw.str("city") ?: "Unknown",
    region = locRaw.str("region").orEmpty(),
    country = locRaw.str("country").orEmpty(),
    latitude = locRaw.num("latitude") ?: return null,
    longitude = locRaw.num("longitude") ?: return null,
    timezone = locRaw.str("timezone").orEmpty(),
    source = source,
  )
  val current = WeatherCurrent(
    time = curRaw.str("time") ?: return null,
    temperatureC = curRaw.num("temperatureC") ?: return null,
    apparentC = curRaw.num("apparentC") ?: 0.0,
    humidityPercent = curRaw.int("humidityPercent") ?: 0,
    weatherCode = curRaw.int("weatherCode") ?: 0,
    isDay = curRaw["isDay"] as? Boolean ?: true,
    precipitationMm = curRaw.num("precipitationMm") ?: 0.0,
    windSpeedKmh = curRaw.num("windSpeedKmh") ?: 0.0,
  )
  val days = root["days"].asList().orEmpty().mapNotNull { entry ->
    val d = entry.asMap() ?: return@mapNotNull null
    val date = d.str("date") ?: return@mapNotNull null
    WeatherDay(
      date = date,
      weatherCode = d.int("weatherCode") ?: 0,
      maxC = d.num("maxC") ?: return@mapNotNull null,
      minC = d.num("minC") ?: return@mapNotNull null,
      precipitationProbability = d.int("precipitationProbability"),
      precipitationSumMm = d.num("precipitationSumMm"),
      sunrise = d.str("sunrise"),
      sunset = d.str("sunset"),
      windMaxKmh = d.num("windMaxKmh"),
      uvIndexMax = d.num("uvIndexMax"),
    )
  }
  if (days.isEmpty()) return null
  WeatherSnapshot(
    location = location,
    current = current,
    days = days,
    timezone = root.str("timezone") ?: location.timezone,
    utcOffsetSeconds = root.int("utcOffsetSeconds") ?: 0,
    fetchedAtMs = fetchedAt,
    locationKey = locationKey,
  )
}.getOrNull()
