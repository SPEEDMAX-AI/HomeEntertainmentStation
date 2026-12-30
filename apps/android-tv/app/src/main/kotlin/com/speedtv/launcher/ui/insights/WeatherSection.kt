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
 * Weather broadcast block for the Insights tab: today's conditions + local date/time/timezone
 * and a 14-day forecast grid (2 rows x 7 days) with exact dates and weekdays.
 *
 * Pure presentation: the parent owns [state] and calls WeatherClient.fetchWeather when
 * [onRefresh] is invoked. Test tags: weather_section, weather_heading, weather_location,
 * weather_refresh, weather_loading, weather_failure, weather_today, weather_day_{yyyy-MM-dd},
 * weather_footnote.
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
  TodayCard(snapshot, today)
  Spacer(Modifier.height(d.space3))
  // Two broadcast weeks: 7 day tiles per row, today first, all 14 days visible.
  Column(verticalArrangement = Arrangement.spacedBy(d.space2)) {
    snapshot.days.chunked(7).forEachIndexed { rowIndex, week ->
      Row(
        Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.spacedBy(d.space2),
      ) {
        week.forEachIndexed { columnIndex, day ->
          DayTile(
            day = day,
            isToday = rowIndex == 0 && columnIndex == 0,
            modifier = Modifier.weight(1f).testTag("weather_day_${day.date}"),
          )
        }
        repeat(7 - week.size) { Spacer(Modifier.weight(1f)) }
      }
    }
  }
  Spacer(Modifier.height(d.space2))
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
private fun TodayCard(snapshot: WeatherSnapshot, today: WeatherDay?) {
  val d = LocalLauncherDimens.current
  val cur = snapshot.current
  val condition = weatherCondition(cur.weatherCode)
  val shape = RoundedCornerShape(d.panelRadius)
  var focused by remember { mutableStateOf(false) }
  Column(
    Modifier
      .fillMaxWidth()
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
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
      // Current conditions: monochrome glyph, big temperature, label + feels-like + high/low.
      Row(Modifier.weight(1.15f), verticalAlignment = Alignment.CenterVertically) {
        WeatherGlyph(
          code = cur.weatherCode,
          isDay = cur.isDay,
          modifier = Modifier.size(64.dp * d.scale),
        )
        Spacer(Modifier.width(d.space4))
        Column {
          Row(verticalAlignment = Alignment.Bottom) {
            Text(
              formatTempC(cur.temperatureC),
              color = TextPrimary,
              fontFamily = DisplayFontFamily,
              fontWeight = FontWeight.Bold,
              fontSize = 68.sp,
              lineHeight = 68.sp,
              maxLines = 1,
            )
            Spacer(Modifier.width(d.space3))
            Column(Modifier.padding(bottom = d.space2)) {
              Text(
                condition.label.uppercase(Locale.US),
                style = LauncherTextStyles.metadata.copy(fontSize = 16.sp, lineHeight = 20.sp, letterSpacing = 1.sp),
                color = TextPrimary,
                maxLines = 1,
              )
              Text(
                "FEELS LIKE ${formatTempC(cur.apparentC)}",
                style = LauncherTextStyles.metadata.copy(fontSize = 13.sp, lineHeight = 16.sp),
                color = TextSecondary,
                maxLines = 1,
              )
            }
          }
          if (today != null) {
            Text(
              "HIGH ${formatTempC(today.maxC)}  ·  LOW ${formatTempC(today.minC)}",
              style = LauncherTextStyles.metadata.copy(fontSize = 14.sp, lineHeight = 18.sp),
              color = TextSecondary,
              maxLines = 1,
            )
          }
        }
      }

      // Local date, weekday, clock time, timezone and sun times at the location.
      Column(Modifier.weight(1.2f).padding(horizontal = d.space5)) {
        Text(
          "TODAY",
          style = LauncherTextStyles.metadata.copy(fontSize = 13.sp, lineHeight = 16.sp, letterSpacing = 1.6.sp),
          color = SpeedRed,
          maxLines = 1,
        )
        Spacer(Modifier.height(d.space1))
        Text(
          formatDateLong(today?.date ?: cur.time.take(10)),
          style = LauncherTextStyles.metadata.copy(fontSize = 20.sp, lineHeight = 26.sp, fontWeight = FontWeight.Bold),
          color = TextPrimary,
          maxLines = 1,
        )
        Spacer(Modifier.height(d.space1))
        Text(
          "LOCAL TIME ${formatLocalTime(cur.time)}  ·  ${snapshot.timezone} (${formatUtcOffset(snapshot.utcOffsetSeconds)})",
          style = LauncherTextStyles.metadata.copy(fontSize = 14.sp, lineHeight = 18.sp),
          color = TextSecondary,
          maxLines = 2,
          overflow = TextOverflow.Ellipsis,
        )
        Text(
          "OBSERVED ${formatDateTime(cur.time)} LOCAL",
          style = LauncherTextStyles.metadata.copy(fontSize = 12.sp, lineHeight = 16.sp),
          color = TextMuted,
          maxLines = 1,
        )
        if (today != null) {
          Spacer(Modifier.height(d.space1))
          Text(
            "SUNRISE ${formatLocalTime(today.sunrise).ifEmpty { "--:--" }}  ·  SUNSET ${formatLocalTime(today.sunset).ifEmpty { "--:--" }}",
            style = LauncherTextStyles.metadata.copy(fontSize = 13.sp, lineHeight = 17.sp),
            color = TextSecondary,
            maxLines = 1,
          )
        }
      }

      // Geolocation: place names + coordinates.
      Column(Modifier.weight(1f)) {
        Text(
          "GEOLOCATION",
          style = LauncherTextStyles.metadata.copy(fontSize = 13.sp, lineHeight = 16.sp, letterSpacing = 1.4.sp),
          color = TextMuted,
          maxLines = 1,
        )
        Text(
          snapshot.location.placeLabel,
          style = LauncherTextStyles.body.copy(fontSize = 18.sp, lineHeight = 22.sp, fontWeight = FontWeight.Bold),
          color = TextPrimary,
          maxLines = 2,
          overflow = TextOverflow.Ellipsis,
        )
        Spacer(Modifier.height(d.space1))
        Text(
          snapshot.location.coordinatesLabel,
          style = LauncherTextStyles.metadata.copy(fontSize = 14.sp, lineHeight = 18.sp),
          color = TextSecondary,
          maxLines = 1,
        )
        Text(
          "SOURCE ${snapshot.location.source.label}",
          style = LauncherTextStyles.metadata.copy(fontSize = 12.sp, lineHeight = 16.sp),
          color = TextMuted,
          maxLines = 1,
        )
      }
    }
    Spacer(Modifier.height(d.space4))
    Row(
      Modifier.fillMaxWidth(),
      horizontalArrangement = Arrangement.spacedBy(d.space2),
    ) {
      StatPill("HUMIDITY", "${cur.humidityPercent}%", Modifier.weight(1f))
      StatPill("WIND", String.format(Locale.US, "%.1f km/h", cur.windSpeedKmh), Modifier.weight(1f))
      StatPill("PRECIP", String.format(Locale.US, "%.1f mm", cur.precipitationMm), Modifier.weight(1f))
      StatPill("RAIN CHANCE", today?.precipitationProbability?.let { "$it%" } ?: "--", Modifier.weight(1f))
      StatPill("UV INDEX", today?.uvIndexMax?.let { String.format(Locale.US, "%.1f", it) } ?: "--", Modifier.weight(1f))
    }
  }
}

@Composable
private fun StatPill(label: String, value: String, modifier: Modifier = Modifier) {
  val d = LocalLauncherDimens.current
  Row(
    modifier
      .clip(RoundedCornerShape(d.controlRadius))
      .background(WidgetSurface)
      .padding(horizontal = d.space3, vertical = d.space2),
    verticalAlignment = Alignment.CenterVertically,
  ) {
    Column {
      Text(
        label,
        style = LauncherTextStyles.metadata.copy(fontSize = 11.sp, lineHeight = 14.sp, letterSpacing = 1.sp),
        color = TextMuted,
        maxLines = 1,
      )
      Text(
        value,
        style = LauncherTextStyles.metadata.copy(fontFamily = DisplayFontFamily, fontSize = 18.sp, lineHeight = 22.sp, fontWeight = FontWeight.Bold),
        color = TextPrimary,
        maxLines = 1,
      )
    }
  }
}

@Composable
private fun DayTile(day: WeatherDay, isToday: Boolean, modifier: Modifier = Modifier) {
  val d = LocalLauncherDimens.current
  val shape = RoundedCornerShape(d.controlRadius)
  val condition = weatherCondition(day.weatherCode)
  Column(
    modifier
      .clip(shape)
      .background(if (isToday) WidgetSurface else RaisedSurface)
      .border(1.dp * d.scale, if (isToday) SpeedRed else Outline, shape)
      .padding(horizontal = d.space3, vertical = d.space3),
  ) {
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
      Text(
        if (isToday) "TODAY" else formatWeekdayShort(day.date),
        style = LauncherTextStyles.metadata.copy(fontFamily = DisplayFontFamily, fontSize = 15.sp, lineHeight = 18.sp, fontWeight = FontWeight.Bold, letterSpacing = 1.sp),
        color = if (isToday) SpeedRed else TextPrimary,
        maxLines = 1,
      )
      Spacer(Modifier.weight(1f))
      if (isToday) {
        Text(
          formatWeekdayShort(day.date),
          style = LauncherTextStyles.metadata.copy(fontSize = 12.sp, lineHeight = 16.sp),
          color = TextMuted,
          maxLines = 1,
        )
      }
    }
    Text(
      formatDateExact(day.date),
      style = LauncherTextStyles.metadata.copy(fontSize = 12.sp, lineHeight = 16.sp),
      color = TextSecondary,
      maxLines = 1,
    )
    Spacer(Modifier.height(d.space2))
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
      WeatherGlyph(
        code = day.weatherCode,
        isDay = true,
        modifier = Modifier.size(32.dp * d.scale),
      )
      Spacer(Modifier.weight(1f))
      Column(horizontalAlignment = Alignment.End) {
        Text(
          formatTempC(day.maxC),
          color = TextPrimary,
          fontFamily = DisplayFontFamily,
          fontWeight = FontWeight.Bold,
          fontSize = 24.sp,
          lineHeight = 26.sp,
          maxLines = 1,
        )
        Text(
          formatTempC(day.minC),
          color = TextMuted,
          fontFamily = DisplayFontFamily,
          fontWeight = FontWeight.Bold,
          fontSize = 16.sp,
          lineHeight = 18.sp,
          maxLines = 1,
        )
      }
    }
    Spacer(Modifier.height(d.space1))
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
      Text(
        condition.label.uppercase(Locale.US),
        style = LauncherTextStyles.metadata.copy(fontSize = 11.sp, lineHeight = 14.sp),
        color = TextSecondary,
        maxLines = 1,
        overflow = TextOverflow.Ellipsis,
        modifier = Modifier.weight(1f),
      )
      val chance = day.precipitationProbability
      if (chance != null) {
        Spacer(Modifier.width(d.space2))
        Text(
          "RAIN $chance%",
          style = LauncherTextStyles.metadata.copy(fontSize = 11.sp, lineHeight = 14.sp),
          color = TextSecondary,
          maxLines = 1,
        )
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
