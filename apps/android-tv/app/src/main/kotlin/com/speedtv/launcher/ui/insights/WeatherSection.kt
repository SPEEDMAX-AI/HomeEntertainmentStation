package com.speedtv.launcher.ui.insights

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.focusable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.speedtv.launcher.runtime.data.weather.WeatherDay
import com.speedtv.launcher.runtime.data.weather.WeatherResult
import com.speedtv.launcher.runtime.data.weather.WeatherSnapshot
import com.speedtv.launcher.runtime.data.weather.formatDateExact
import com.speedtv.launcher.runtime.data.weather.formatDateLong
import com.speedtv.launcher.runtime.data.weather.formatDateTime
import com.speedtv.launcher.runtime.data.weather.formatLocalTime
import com.speedtv.launcher.runtime.data.weather.formatTempC
import com.speedtv.launcher.runtime.data.weather.formatUtcOffset
import com.speedtv.launcher.runtime.data.weather.formatWeekdayShort
import com.speedtv.launcher.runtime.data.weather.weatherCondition
import com.speedtv.launcher.ui.components.dottedFocusBorder
import com.speedtv.launcher.ui.theme.DisplayFontFamily
import com.speedtv.launcher.ui.theme.FocusIvory
import com.speedtv.launcher.ui.theme.LauncherTextStyles
import com.speedtv.launcher.ui.theme.LocalLauncherDimens
import com.speedtv.launcher.ui.theme.Outline
import com.speedtv.launcher.ui.theme.RaisedSurface
import com.speedtv.launcher.ui.theme.SpeedRed
import com.speedtv.launcher.ui.theme.TextMuted
import com.speedtv.launcher.ui.theme.TextPrimary
import com.speedtv.launcher.ui.theme.TextSecondary
import com.speedtv.launcher.ui.theme.WidgetSurface
import java.util.Locale

/**
 * Weather broadcast block for the Insights tab, laid out as two side-by-side cards:
 *  - Left: today's conditions, full weekday + exact date, local time, timezone, sun times,
 *    stat pills and geolocation.
 *  - Right: a 14-day forecast grid (4 columns x 4 rows) with weekday, exact date, glyph, hi/lo
 *    and rain chance for every day.
 *
 * Pure presentation: the parent owns [state] and calls WeatherClient.fetchWeather when
 * [onRefresh] is invoked. Test tags: weather_section, weather_heading, weather_location,
 * weather_refresh, weather_loading, weather_failure, weather_today, weather_forecast,
 * weather_day_{yyyy-MM-dd}, weather_footnote.
 */
@Composable
fun WeatherSection(
  state: WeatherResult,
  onRefresh: () -> Unit,
  modifier: Modifier = Modifier,
) {
  val d = LocalLauncherDimens.current
  Column(modifier.fillMaxWidth().testTag("weather_section")) {
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
      Text("Weather", style = LauncherTextStyles.sectionTitle, maxLines = 1, modifier = Modifier.testTag("weather_heading"))
      Spacer(Modifier.width(d.space3))
      Box(Modifier.size(8.dp * d.scale).clip(CircleShape).background(SpeedRed))
      Spacer(Modifier.width(d.space4))
      if (state is WeatherResult.Success) {
        Text(
          state.snapshot.location.placeLabel,
          style = LauncherTextStyles.metadata.copy(fontSize = 14.sp, lineHeight = 18.sp),
          color = TextSecondary,
          maxLines = 1,
          overflow = TextOverflow.Ellipsis,
          modifier = Modifier.weight(1f).testTag("weather_location"),
        )
      } else {
        Spacer(Modifier.weight(1f))
      }
      Spacer(Modifier.width(d.space4))
      RefreshChip("↻ REFRESH", "weather_refresh", onRefresh)
    }
    Spacer(Modifier.height(d.space3))
    when (state) {
      is WeatherResult.Loading -> WeatherMessage("Loading weather forecast…", "weather_loading")
      is WeatherResult.Failure -> WeatherMessage(state.message.ifBlank { "Could not load weather" }, "weather_failure")
      is WeatherResult.Success -> WeatherContent(state.snapshot, state.fromCache)
    }
  }
}

@Composable
private fun WeatherMessage(message: String, tag: String) {
  val d = LocalLauncherDimens.current
  Box(
    Modifier
      .fillMaxWidth()
      .clip(RoundedCornerShape(d.panelRadius))
      .background(RaisedSurface)
      .padding(horizontal = d.space5, vertical = d.space6)
      .testTag(tag),
    contentAlignment = Alignment.CenterStart,
  ) {
    Text(message, style = LauncherTextStyles.body, color = TextSecondary, maxLines = 3, overflow = TextOverflow.Ellipsis)
  }
}

@Composable
private fun WeatherContent(snapshot: WeatherSnapshot, fromCache: Boolean) {
  val d = LocalLauncherDimens.current
  val today = snapshot.days.firstOrNull()
  Row(
    Modifier.fillMaxWidth().height(430.dp * d.scale),
    horizontalArrangement = Arrangement.spacedBy(d.space3),
  ) {
    TodayCard(snapshot, today, Modifier.weight(1f).fillMaxHeight())
    ForecastCard(snapshot.days, Modifier.weight(1.16f).fillMaxHeight())
  }
  Spacer(Modifier.height(d.space3))
  val source = snapshot.location.source.label
  val cached = if (fromCache) " · CACHED" else ""
  Text(
    "OPEN-METEO · ${snapshot.days.size}-DAY FORECAST · LOCATION $source · ${snapshot.location.coordinatesLabel} · " +
      "TZ ${snapshot.timezone} (${formatUtcOffset(snapshot.utcOffsetSeconds)})$cached",
    style = LauncherTextStyles.metadata,
    color = TextMuted,
    maxLines = 2,
    overflow = TextOverflow.Ellipsis,
    modifier = Modifier.testTag("weather_footnote"),
  )
}

@Composable
private fun TodayCard(snapshot: WeatherSnapshot, today: WeatherDay?, modifier: Modifier = Modifier) {
  val d = LocalLauncherDimens.current
  val cur = snapshot.current
  val condition = weatherCondition(cur.weatherCode)
  val shape = RoundedCornerShape(d.panelRadius)
  var focused by remember { mutableStateOf(false) }
  Column(
    modifier
      .clip(shape)
      .background(RaisedSurface)
      .border(1.dp * d.scale, Outline, shape)
      .onFocusChanged { focused = it.isFocused }
      .focusable()
      .dottedFocusBorder(
        visible = focused,
        color = TextPrimary,
        cornerRadius = d.panelRadius,
        dotDiameter = 3.dp * d.scale,
        inset = 2.dp * d.scale,
      )
      .padding(d.space5)
      .testTag("weather_today"),
  ) {
    // Current conditions: monochrome glyph + big temperature + label.
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
      WeatherGlyph(
        code = cur.weatherCode,
        isDay = cur.isDay,
        modifier = Modifier.size(128.dp * d.scale),
      )
      Spacer(Modifier.width(d.space4))
      Text(
        formatTempC(cur.temperatureC),
        color = TextPrimary,
        fontFamily = DisplayFontFamily,
        fontWeight = FontWeight.Bold,
        fontSize = 74.sp,
        lineHeight = 76.sp,
        maxLines = 1,
      )
      Spacer(Modifier.width(d.space3))
      Column(Modifier.weight(1f)) {
        Text(
          condition.label.uppercase(Locale.US),
          style = LauncherTextStyles.metadata.copy(fontSize = 18.sp, lineHeight = 22.sp, letterSpacing = 1.sp),
          color = TextPrimary,
          maxLines = 1,
          overflow = TextOverflow.Ellipsis,
        )
        Spacer(Modifier.height(d.space1))
        Text(
          "FEELS LIKE ${formatTempC(cur.apparentC)}" +
            if (today != null) "  ·  HIGH ${formatTempC(today.maxC)} / LOW ${formatTempC(today.minC)}" else "",
          style = LauncherTextStyles.metadata.copy(fontSize = 14.sp, lineHeight = 18.sp),
          color = TextSecondary,
          maxLines = 2,
          overflow = TextOverflow.Ellipsis,
        )
      }
    }
    Spacer(Modifier.height(d.space3))
    // Weekday + exact date, local clock/timezone, sun times and observation time.
    Text(
      formatDateLong(today?.date ?: cur.time.take(10)),
      style = LauncherTextStyles.metadata.copy(fontFamily = DisplayFontFamily, fontSize = 22.sp, lineHeight = 27.sp, fontWeight = FontWeight.Bold),
      color = TextPrimary,
      maxLines = 1,
      overflow = TextOverflow.Ellipsis,
    )
    Text(
      "LOCAL TIME ${formatLocalTime(cur.time)}  ·  ${snapshot.timezone} (${formatUtcOffset(snapshot.utcOffsetSeconds)})",
      style = LauncherTextStyles.metadata.copy(fontSize = 15.sp, lineHeight = 21.sp),
      color = TextSecondary,
      maxLines = 1,
      overflow = TextOverflow.Ellipsis,
    )
    Spacer(Modifier.height(2.dp * d.scale))
    Text(
      if (today != null) {
        "SUNRISE ${formatLocalTime(today.sunrise).ifEmpty { "--:--" }}  ·  SUNSET ${formatLocalTime(today.sunset).ifEmpty { "--:--" }}  ·  OBSERVED ${formatDateTime(cur.time)} LOCAL"
      } else {
        "OBSERVED ${formatDateTime(cur.time)} LOCAL"
      },
      style = LauncherTextStyles.metadata.copy(fontSize = 13.sp, lineHeight = 18.sp),
      color = TextMuted,
      maxLines = 1,
      overflow = TextOverflow.Ellipsis,
    )
    Spacer(Modifier.weight(1f))
    // Two rows of stat pills.
    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(d.space2)) {
      StatPill("HUMIDITY", "${cur.humidityPercent}%", Modifier.weight(1f))
      StatPill("WIND", String.format(Locale.US, "%.1f km/h", cur.windSpeedKmh), Modifier.weight(1f))
      StatPill("PRECIP", String.format(Locale.US, "%.1f mm", cur.precipitationMm), Modifier.weight(1f))
    }
    Spacer(Modifier.height(d.space3))
    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(d.space2)) {
      StatPill("RAIN CHANCE", today?.precipitationProbability?.let { "$it%" } ?: "--", Modifier.weight(1f))
      StatPill("UV INDEX", today?.uvIndexMax?.let { String.format(Locale.US, "%.1f", it) } ?: "--", Modifier.weight(1f))
      StatPill(
        "HIGH / LOW",
        if (today != null) "${formatTempC(today.maxC)} / ${formatTempC(today.minC)}" else "--",
        Modifier.weight(1f),
      )
    }
  }
}

@Composable
private fun ForecastCard(days: List<WeatherDay>, modifier: Modifier = Modifier) {
  val d = LocalLauncherDimens.current
  val shape = RoundedCornerShape(d.panelRadius)
  Column(
    modifier
      .clip(shape)
      .background(RaisedSurface)
      .border(1.dp * d.scale, Outline, shape)
      .padding(d.space4)
      .testTag("weather_forecast"),
  ) {
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
      Text(
        "${days.size}-DAY FORECAST",
        style = LauncherTextStyles.metadata.copy(fontSize = 14.sp, lineHeight = 18.sp, letterSpacing = 1.4.sp),
        color = TextMuted,
        maxLines = 1,
      )
      Spacer(Modifier.weight(1f))
      Text(
        "WEEKDAY · EXACT DATE · HIGH/LOW · RAIN",
        style = LauncherTextStyles.metadata.copy(fontSize = 11.sp, lineHeight = 14.sp, letterSpacing = 1.sp),
        color = TextMuted,
        maxLines = 1,
        overflow = TextOverflow.Ellipsis,
      )
    }
    Spacer(Modifier.height(d.space3))
    Column(Modifier.fillMaxWidth().weight(1f), verticalArrangement = Arrangement.spacedBy(d.space2)) {
      days.chunked(3).forEachIndexed { rowIndex, week ->
        Row(
          Modifier.fillMaxWidth().weight(1f),
          horizontalArrangement = Arrangement.spacedBy(d.space2),
        ) {
          week.forEachIndexed { columnIndex, day ->
            DayTile(
              day = day,
              isToday = rowIndex == 0 && columnIndex == 0,
              modifier = Modifier.weight(1f).fillMaxHeight().testTag("weather_day_${day.date}"),
            )
          }
          repeat(3 - week.size) { Spacer(Modifier.weight(1f)) }
        }
      }
    }
  }
}

@Composable
private fun StatPill(label: String, value: String, modifier: Modifier = Modifier) {
  val d = LocalLauncherDimens.current
  Column(
    modifier
      .clip(RoundedCornerShape(d.controlRadius))
      .background(WidgetSurface)
      .padding(horizontal = d.space3, vertical = 10.dp * d.scale),
  ) {
    Text(
      label,
      style = LauncherTextStyles.metadata.copy(fontSize = 11.sp, lineHeight = 14.sp, letterSpacing = 1.sp),
      color = TextMuted,
      maxLines = 1,
      overflow = TextOverflow.Ellipsis,
    )
    Text(
      value,
      style = LauncherTextStyles.metadata.copy(fontFamily = DisplayFontFamily, fontSize = 17.sp, lineHeight = 21.sp, fontWeight = FontWeight.Bold),
      color = TextPrimary,
      maxLines = 1,
      overflow = TextOverflow.Ellipsis,
    )
  }
}

@Composable
private fun DayTile(day: WeatherDay, isToday: Boolean, modifier: Modifier = Modifier) {
  val d = LocalLauncherDimens.current
  val shape = RoundedCornerShape(d.controlRadius)
  val condition = weatherCondition(day.weatherCode)
  Row(
    modifier
      .clip(shape)
      .background(WidgetSurface)
      .border(1.dp * d.scale, if (isToday) SpeedRed else Outline, shape)
      .padding(horizontal = d.space2, vertical = 9.dp * d.scale),
    verticalAlignment = Alignment.CenterVertically,
  ) {
    Column(Modifier.weight(1f)) {
      Text(
        if (isToday) "TODAY" else formatWeekdayShort(day.date),
        style = LauncherTextStyles.metadata.copy(fontFamily = DisplayFontFamily, fontSize = 14.sp, lineHeight = 16.sp, fontWeight = FontWeight.Bold, letterSpacing = 1.sp),
        color = if (isToday) SpeedRed else TextPrimary,
        maxLines = 1,
      )
      Text(
        formatDateExact(day.date),
        style = LauncherTextStyles.metadata.copy(fontSize = 10.sp, lineHeight = 12.sp),
        color = TextSecondary,
        maxLines = 1,
        overflow = TextOverflow.Ellipsis,
      )
      Text(
        condition.label.uppercase(Locale.US),
        style = LauncherTextStyles.metadata.copy(fontSize = 10.sp, lineHeight = 12.sp),
        color = TextMuted,
        maxLines = 1,
        overflow = TextOverflow.Ellipsis,
      )
    }
    Spacer(Modifier.width(d.space1))
    Column(horizontalAlignment = Alignment.End) {
      Row(verticalAlignment = Alignment.CenterVertically) {
        WeatherGlyph(
          code = day.weatherCode,
          isDay = true,
          modifier = Modifier.size(20.dp * d.scale),
        )
        Spacer(Modifier.width(4.dp * d.scale))
        Text(
          formatTempC(day.maxC),
          color = TextPrimary,
          fontFamily = DisplayFontFamily,
          fontWeight = FontWeight.Bold,
          fontSize = 21.sp,
          lineHeight = 23.sp,
          maxLines = 1,
        )
      }
      Row(verticalAlignment = Alignment.CenterVertically) {
        Text(
          formatTempC(day.minC),
          color = TextMuted,
          fontFamily = DisplayFontFamily,
          fontWeight = FontWeight.Bold,
          fontSize = 14.sp,
          lineHeight = 16.sp,
          maxLines = 1,
        )
        val chance = day.precipitationProbability
        if (chance != null) {
          Spacer(Modifier.width(4.dp * d.scale))
          Text(
            "$chance%",
            style = LauncherTextStyles.metadata.copy(fontSize = 10.sp, lineHeight = 12.sp),
            color = TextSecondary,
            maxLines = 1,
          )
        }
      }
    }
  }
}

/** Same high-contrast pill language as the Trending filters (ivory focus, near-black text). */
@Composable
private fun RefreshChip(text: String, tag: String, onClick: () -> Unit) {
  val d = LocalLauncherDimens.current
  var focused by remember { mutableStateOf(false) }
  val shape = RoundedCornerShape(d.controlRadius)
  Box(
    Modifier
      .testTag(tag)
      .clip(shape)
      .background(if (focused) FocusIvory else RaisedSurface)
      .border(1.dp * d.scale, if (focused) Color.Transparent else Outline, shape)
      .onFocusChanged { focused = it.isFocused }
      .clickable(
        interactionSource = remember { MutableInteractionSource() },
        indication = null,
        role = Role.Button,
        onClick = onClick,
      )
      .padding(horizontal = 18.dp * d.scale, vertical = 9.dp * d.scale),
    contentAlignment = Alignment.Center,
  ) {
    Text(
      text,
      style = LauncherTextStyles.metadata.copy(
        fontFamily = DisplayFontFamily,
        fontSize = 15.sp,
        lineHeight = 19.sp,
        fontWeight = FontWeight.Bold,
        letterSpacing = 1.sp,
      ),
      color = if (focused) Color(0xFF080A0A) else TextSecondary,
      maxLines = 1,
    )
  }
}
