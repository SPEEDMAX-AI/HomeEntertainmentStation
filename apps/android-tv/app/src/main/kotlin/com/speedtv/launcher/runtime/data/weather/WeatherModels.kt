package com.speedtv.launcher.runtime.data.weather

import java.util.Calendar
import java.util.Locale

/** Where the weather location came from. */
enum class WeatherLocationSource(val label: String) {
  SETTING("MANUAL"),
  IP("IP AUTO-DETECT"),
  DEFAULT("DEFAULT"),
}

/**
 * Geolocation for the forecast: city/region/country names, coordinates and IANA timezone.
 * Coordinates are decimal degrees (WGS 84); negative latitude = south, negative longitude = west.
 */
data class WeatherLocation(
  val city: String,
  val region: String,
  val country: String,
  val latitude: Double,
  val longitude: Double,
  val timezone: String,
  val source: WeatherLocationSource = WeatherLocationSource.IP,
) {
  /** "San Jose, California, United States" with blank/duplicate parts collapsed. */
  val placeLabel: String
    get() = listOf(city, region, country)
      .map { it.trim() }
      .filter { it.isNotEmpty() }
      .distinctBy { it.lowercase(Locale.US) }
      .joinToString(", ")

  /** "37.339°N, 121.895°W". */
  val coordinatesLabel: String
    get() = formatCoordinates(latitude, longitude)
}

/** Current conditions reported by Open-Meteo (values already in metric units). */
data class WeatherCurrent(
  /** Local ISO date-time at the location, e.g. "2026-12-30T11:00". */
  val time: String,
  val temperatureC: Double,
  val apparentC: Double,
  val humidityPercent: Int,
  val weatherCode: Int,
  val isDay: Boolean,
  val precipitationMm: Double,
  val windSpeedKmh: Double,
)

/** One forecast day (local date at the location). */
data class WeatherDay(
  /** ISO date, e.g. "2026-12-30". */
  val date: String,
  val weatherCode: Int,
  val maxC: Double,
  val minC: Double,
  val precipitationProbability: Int?,
  val precipitationSumMm: Double?,
  /** Local ISO date-time, e.g. "2026-12-30T06:51". */
  val sunrise: String?,
  val sunset: String?,
  val windMaxKmh: Double?,
  val uvIndexMax: Double?,
)

/** Complete two-week weather snapshot for one location. */
data class WeatherSnapshot(
  val location: WeatherLocation,
  val current: WeatherCurrent,
  val days: List<WeatherDay>,
  val timezone: String,
  val utcOffsetSeconds: Int,
  val fetchedAtMs: Long,
  /** Preferences fingerprint the cache entry was fetched for ("ip" or city/lat-lon override). */
  val locationKey: String = "ip",
)

sealed interface WeatherResult {
  data object Loading : WeatherResult
  data class Success(val snapshot: WeatherSnapshot, val fromCache: Boolean = false) : WeatherResult
  data class Failure(val message: String) : WeatherResult
}

/** Human label + glyph for a WMO weather interpretation code returned by Open-Meteo. */
data class WeatherCondition(val label: String, val emoji: String, val nightEmoji: String? = null) {
  fun emojiFor(isDay: Boolean): String = if (!isDay && nightEmoji != null) nightEmoji else emoji
}

/** WMO weather code -> label/emoji. https://open-meteo.com/en/docs (weather_code). */
fun weatherCondition(code: Int): WeatherCondition = when (code) {
  0 -> WeatherCondition("Clear sky", "☀️", "🌙")
  1 -> WeatherCondition("Mainly clear", "🌤️", "🌙")
  2 -> WeatherCondition("Partly cloudy", "⛅", "☁️")
  3 -> WeatherCondition("Overcast", "☁️")
  45, 48 -> WeatherCondition("Fog", "🌫️")
  51, 53, 55 -> WeatherCondition("Drizzle", "🌦️")
  56, 57 -> WeatherCondition("Freezing drizzle", "🌧️")
  61 -> WeatherCondition("Light rain", "🌦️")
  63 -> WeatherCondition("Rain", "🌧️")
  65 -> WeatherCondition("Heavy rain", "🌧️")
  66, 67 -> WeatherCondition("Freezing rain", "🌧️")
  71 -> WeatherCondition("Light snow", "🌨️")
  73 -> WeatherCondition("Snow", "❄️")
  75 -> WeatherCondition("Heavy snow", "❄️")
  77 -> WeatherCondition("Snow grains", "❄️")
  80 -> WeatherCondition("Rain showers", "🌦️")
  81, 82 -> WeatherCondition("Heavy showers", "🌧️")
  85, 86 -> WeatherCondition("Snow showers", "🌨️")
  95 -> WeatherCondition("Thunderstorm", "⛈️")
  96, 99 -> WeatherCondition("Thunderstorm, hail", "⛈️")
  else -> WeatherCondition("Unknown", "🌡️")
}

/** "11°" — rounded whole degrees in Celsius, used for compact forecast tiles. */
fun formatTempC(value: Double): String = "${Math.round(value)}°"

/** "37.339°N, 121.895°W". */
fun formatCoordinates(latitude: Double, longitude: Double): String = String.format(
  Locale.US,
  "%.3f°%s, %.3f°%s",
  Math.abs(latitude), if (latitude >= 0) "N" else "S",
  Math.abs(longitude), if (longitude >= 0) "E" else "W",
)

/** "UTC+08:00", "UTC-08:00", "UTC+05:30". */
fun formatUtcOffset(utcOffsetSeconds: Int): String {
  val sign = if (utcOffsetSeconds < 0) "-" else "+"
  val totalMinutes = Math.abs(utcOffsetSeconds) / 60
  val hours = totalMinutes / 60
  val minutes = totalMinutes % 60
  return String.format(Locale.US, "UTC%s%02d:%02d", sign, hours, minutes)
}

private val WEEKDAYS_LONG = arrayOf(
  "SUNDAY", "MONDAY", "TUESDAY", "WEDNESDAY", "THURSDAY", "FRIDAY", "SATURDAY",
)
private val WEEKDAYS_SHORT = arrayOf("SUN", "MON", "TUE", "WED", "THU", "FRI", "SAT")
private val MONTHS_SHORT = arrayOf(
  "JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC",
)

/** Calendar fields for an ISO date ("yyyy-MM-dd") or ISO date-time ("yyyy-MM-ddTHH:mm"). */
private data class IsoParts(val year: Int, val month: Int, val day: Int, val hour: Int, val minute: Int, val dayOfWeek: Int)

private fun parseIso(raw: String?): IsoParts? {
  if (raw.isNullOrBlank() || raw.length < 10) return null
  val year = raw.substring(0, 4).toIntOrNull() ?: return null
  val month = raw.substring(5, 7).toIntOrNull() ?: return null
  val day = raw.substring(8, 10).toIntOrNull() ?: return null
  val hour = raw.takeIf { it.length >= 16 }?.substring(11, 13)?.toIntOrNull() ?: 0
  val minute = raw.takeIf { it.length >= 16 }?.substring(14, 16)?.toIntOrNull() ?: 0
  if (month !in 1..12 || day !in 1..31 || hour !in 0..23 || minute !in 0..59) return null
  val calendar = Calendar.getInstance(Locale.US).apply {
    isLenient = false
    clear()
    set(year, month - 1, day, hour, minute, 0)
  }
  return runCatching { calendar.timeInMillis }.getOrNull()?.let {
    IsoParts(year, month, day, hour, minute, calendar.get(Calendar.DAY_OF_WEEK))
  }
}

/** "WEDNESDAY" (or "" when unparseable). */
fun formatWeekdayLong(isoDate: String?): String = parseIso(isoDate)?.let { WEEKDAYS_LONG[it.dayOfWeek - 1] } ?: ""

/** "WED" (or "" when unparseable). */
fun formatWeekdayShort(isoDate: String?): String = parseIso(isoDate)?.let { WEEKDAYS_SHORT[it.dayOfWeek - 1] } ?: ""

/** "30 DEC 2026" — exact calendar date. */
fun formatDateExact(isoDate: String?): String {
  val p = parseIso(isoDate) ?: return ""
  return String.format(Locale.US, "%02d %s %04d", p.day, MONTHS_SHORT[p.month - 1], p.year)
}

/** "WEDNESDAY, 30 DECEMBER 2026" — full weekday + exact date. */
fun formatDateLong(isoDate: String?): String {
  val p = parseIso(isoDate) ?: return ""
  val months = arrayOf(
    "JANUARY", "FEBRUARY", "MARCH", "APRIL", "MAY", "JUNE",
    "JULY", "AUGUST", "SEPTEMBER", "OCTOBER", "NOVEMBER", "DECEMBER",
  )
  return String.format(Locale.US, "%s, %02d %s %04d", WEEKDAYS_LONG[p.dayOfWeek - 1], p.day, months[p.month - 1], p.year)
}

/** "11:00" local clock time from an ISO date-time ("" when missing). */
fun formatLocalTime(isoDateTime: String?): String {
  val p = parseIso(isoDateTime) ?: return ""
  return String.format(Locale.US, "%02d:%02d", p.hour, p.minute)
}

/** "30 DEC 2026 · 11:00" — exact date + local clock time for the location. */
fun formatDateTime(isoDateTime: String?): String {
  val date = formatDateExact(isoDateTime?.take(10))
  val time = formatLocalTime(isoDateTime)
  return when {
    date.isNotEmpty() && time.isNotEmpty() -> "$date · $time"
    date.isNotEmpty() -> date
    else -> ""
  }
}
