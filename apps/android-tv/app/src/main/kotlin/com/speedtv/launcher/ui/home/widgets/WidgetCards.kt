package com.speedtv.launcher.ui.home.widgets

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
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
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.speedtv.launcher.clock.ClockSnapshot
import com.speedtv.launcher.data.WidgetContentKind
import com.speedtv.launcher.data.WidgetDefinition
import com.speedtv.launcher.ui.LauncherAction
import com.speedtv.launcher.ui.components.dottedFocusBorder
import com.speedtv.launcher.ui.components.rememberReducedMotion
import com.speedtv.launcher.ui.focus.FocusId
import com.speedtv.launcher.ui.focus.LocalLauncherFocusedId
import com.speedtv.launcher.ui.focus.launcherFocus
import com.speedtv.launcher.ui.theme.DisplayFontFamily
import com.speedtv.launcher.ui.theme.IdleDottedBorder
import com.speedtv.launcher.ui.theme.LauncherTextStyles
import com.speedtv.launcher.ui.theme.LocalLauncherDimens
import com.speedtv.launcher.ui.theme.MetaFontFamily
import com.speedtv.launcher.ui.theme.SpeedRed
import com.speedtv.launcher.ui.theme.StockDown
import com.speedtv.launcher.ui.theme.TextMuted
import com.speedtv.launcher.ui.theme.TextPrimary
import com.speedtv.launcher.ui.theme.TextSecondary
import com.speedtv.launcher.ui.theme.WidgetSurface

@Composable
fun WidgetCard(
  definition: WidgetDefinition,
  clock: ClockSnapshot?,
  onAction: (LauncherAction) -> Unit,
  modifier: Modifier = Modifier,
) {
  val d = LocalLauncherDimens.current
  val id = FocusId.HomeWidget(definition.id)
  val focused = LocalLauncherFocusedId.current == id
  val reducedMotion = rememberReducedMotion()
  val translation by animateFloatAsState(
    if (focused && !reducedMotion) -4.dp.value * d.scale else 0f,
    tween(if (reducedMotion) 0 else 150),
    label = "widgetLift",
  )
  val shape = RoundedCornerShape(d.widgetRadius)
  val accessibleLabel = when (definition.kind) {
    WidgetContentKind.GALLERY -> "Photo gallery, four photos"
    WidgetContentKind.SECONDS_CLOCK, WidgetContentKind.MINI_CLOCK -> "${definition.name}, ${clock?.time ?: "current time"}"
    else -> "${definition.name}, ${definition.detail}"
  }
  Box(
    modifier
      .fillMaxSize()
      .graphicsLayer { translationY = translation.dp.toPx() }
      .shadow(if (focused) 20.dp * d.scale else 3.dp * d.scale, shape, clip = false)
      .clip(shape)
      .background(WidgetSurface)
      .dottedFocusBorder(
        visible = true,
        color = if (focused) TextPrimary else IdleDottedBorder,
        cornerRadius = d.widgetRadius,
        dotDiameter = (if (focused) 2.5f else 1f).dp * d.scale,
        inset = 2.dp * d.scale,
      )
      .launcherFocus(id, accessibleLabel, onAction, { onAction(LauncherAction.ActivateWidget(definition.id)) }),
  ) {
    when (definition.kind) {
      WidgetContentKind.WEATHER -> WeatherWidget(clock)
      WidgetContentKind.CALENDAR -> CalendarWidget(clock)
      WidgetContentKind.SECONDS_CLOCK -> SecondsClockWidget(clock)
      WidgetContentKind.STOCKS -> StocksWidget()
      WidgetContentKind.KANJI -> KanjiWidget()
      WidgetContentKind.GROK -> GrokWidget()
      WidgetContentKind.NEWS -> NewsWidget()
      WidgetContentKind.MINI_WEATHER -> MiniWeatherWidget()
      WidgetContentKind.MINI_CLOCK -> MiniClockWidget(clock)
      WidgetContentKind.MINI_DATE -> MiniDateWidget(clock)
      WidgetContentKind.MINI_MUSIC -> MiniMusicWidget()
      WidgetContentKind.GALLERY -> WidgetGalleryCard()
    }
  }
}

@Composable
private fun WidgetHeader(title: String) {
  val d = LocalLauncherDimens.current
  Row(verticalAlignment = Alignment.CenterVertically) {
    Text(title, style = LauncherTextStyles.metadata, color = TextSecondary, maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.weight(1f))
    Spacer(Modifier.width(d.space2))
    Box(Modifier.size(4.dp * d.scale).clip(CircleShape).background(SpeedRed))
  }
}

@Composable
private fun WeatherWidget(clock: ClockSnapshot?) {
  val d = LocalLauncherDimens.current
  Column(Modifier.fillMaxSize().padding(horizontal = 22.dp * d.scale, vertical = d.space5)) {
    WidgetHeader("Weather · London · ${clock?.shortDate ?: "Today"}")
    Row(Modifier.weight(1f), verticalAlignment = Alignment.CenterVertically) {
      Text("☼", color = TextSecondary, fontSize = 54.sp, fontFamily = DisplayFontFamily)
      Spacer(Modifier.width(d.space3))
      Text("22°", style = LauncherTextStyles.weatherDisplay)
      Spacer(Modifier.width(d.space3))
      Column {
        Text("Partly cloudy", style = LauncherTextStyles.body, maxLines = 1)
        Text("H 24°  /  L 16°", style = LauncherTextStyles.metadata)
      }
    }
    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
      Text("Wind  12 km/h", style = LauncherTextStyles.metadata)
      Text("Humidity  58%", style = LauncherTextStyles.metadata)
    }
  }
}

@Composable
private fun CalendarWidget(clock: ClockSnapshot?) {
  val d = LocalLauncherDimens.current
  val day = clock?.shortDate?.substringAfterLast(' ')?.toIntOrNull() ?: 1
  Column(Modifier.fillMaxSize().padding(horizontal = d.space4, vertical = 14.dp * d.scale)) {
    WidgetHeader("Calendar")
    Row(verticalAlignment = Alignment.Bottom) {
      Text(clock?.weekday ?: "Today", color = TextSecondary, fontSize = 13.sp, modifier = Modifier.weight(1f), maxLines = 1)
      Text(day.toString(), color = TextPrimary, fontFamily = DisplayFontFamily, fontWeight = FontWeight.Bold, fontSize = 28.sp, lineHeight = 28.sp)
    }
    Text(clock?.monthYear ?: "", style = LauncherTextStyles.metadata, maxLines = 1)
    Spacer(Modifier.height(d.space1))
    Row(Modifier.fillMaxWidth()) {
      listOf("M", "T", "W", "T", "F", "S", "S").forEach {
        Text(it, style = LauncherTextStyles.metadata, fontSize = 9.sp, lineHeight = 11.sp, modifier = Modifier.weight(1f), maxLines = 1)
      }
    }
    clock?.calendarCells?.chunked(7)?.forEach { week ->
      Row(Modifier.fillMaxWidth().weight(1f), verticalAlignment = Alignment.CenterVertically) {
        week.forEach { cell ->
          Box(Modifier.weight(1f), contentAlignment = Alignment.Center) {
            Column(horizontalAlignment = Alignment.CenterHorizontally) {
              Text(cell.day?.toString().orEmpty(), color = if (cell.isToday) TextPrimary else TextSecondary, fontFamily = MetaFontFamily, fontSize = 9.sp, lineHeight = 10.sp, maxLines = 1)
              Box(Modifier.size(2.dp * d.scale).clip(CircleShape).background(if (cell.isToday) SpeedRed else androidx.compose.ui.graphics.Color.Transparent))
            }
          }
        }
      }
    }
  }
}

@Composable
private fun SecondsClockWidget(clock: ClockSnapshot?) {
  val d = LocalLauncherDimens.current
  Column(Modifier.fillMaxSize().padding(horizontal = 22.dp * d.scale, vertical = d.space4)) {
    WidgetHeader("Seconds clock")
    Text(clock?.seconds ?: "00", style = LauncherTextStyles.secondsDisplay, maxLines = 1)
    Text("seconds", style = LauncherTextStyles.metadata)
    Spacer(Modifier.weight(1f))
    Row(verticalAlignment = Alignment.Bottom) {
      Text(clock?.time ?: "--:--", color = TextPrimary, fontFamily = DisplayFontFamily, fontWeight = FontWeight.Bold, fontSize = 22.sp)
      Spacer(Modifier.width(d.space2))
      Text("local time", style = LauncherTextStyles.metadata)
    }
  }
}

@Composable
private fun StocksWidget() {
  val d = LocalLauncherDimens.current
  val stocks = listOf(
    Triple("S&P 500", "5,842.16", "+0.62%"),
    Triple("NASDAQ", "19,218.40", "+1.08%"),
    Triple("NIKKEI", "40,281.55", "−0.34%"),
  )
  Column(Modifier.fillMaxSize().padding(horizontal = 22.dp * d.scale, vertical = d.space4)) {
    WidgetHeader("Markets")
    Spacer(Modifier.height(d.space2))
    stocks.forEachIndexed { index, stock ->
      Row(Modifier.weight(1f), verticalAlignment = Alignment.CenterVertically) {
        Text(stock.first, style = LauncherTextStyles.body, fontSize = 13.sp, modifier = Modifier.width(90.dp * d.scale), maxLines = 1)
        Text(stock.second, style = LauncherTextStyles.metadata, color = TextPrimary, modifier = Modifier.weight(1f), maxLines = 1)
        Text(stock.third, style = LauncherTextStyles.metadata, color = if (index == 2) StockDown else TextSecondary, maxLines = 1)
      }
    }
  }
}

@Composable
private fun KanjiWidget() {
  val d = LocalLauncherDimens.current
  Column(Modifier.fillMaxSize().padding(horizontal = 22.dp * d.scale, vertical = d.space4)) {
    WidgetHeader("汉字")
    Spacer(Modifier.weight(1f))
    Text("汉字", style = LauncherTextStyles.kanjiDisplay)
    Row(verticalAlignment = Alignment.Bottom) {
      Text("hàn zì", style = LauncherTextStyles.body, fontSize = 18.sp)
      Spacer(Modifier.width(d.space3))
      Text("Chinese character", style = LauncherTextStyles.metadata, maxLines = 1)
    }
    Spacer(Modifier.weight(1f))
  }
}

@Composable
private fun GrokWidget() {
  val d = LocalLauncherDimens.current
  Column(Modifier.fillMaxSize().padding(horizontal = 22.dp * d.scale, vertical = d.space5)) {
    WidgetHeader("Grok")
    Text("Ask anything.", color = TextPrimary, fontFamily = DisplayFontFamily, fontWeight = FontWeight.Bold, fontSize = 34.sp, modifier = Modifier.weight(1f))
    Row(Modifier.fillMaxWidth().clip(RoundedCornerShape(d.controlRadius)).background(TextPrimary.copy(alpha = .06f)).padding(d.space3), verticalAlignment = Alignment.CenterVertically) {
      Text("What should we watch tonight?", style = LauncherTextStyles.body, fontSize = 13.sp, modifier = Modifier.weight(1f), maxLines = 1, overflow = TextOverflow.Ellipsis)
      Text("↵", color = TextSecondary, fontSize = 18.sp)
    }
  }
}

@Composable
private fun NewsWidget() {
  val d = LocalLauncherDimens.current
  val stories = listOf(
    "Show HN: I built a tiny TV launcher",
    "The craft of fast, quiet interfaces",
    "Why local-first software wins",
  )
  Column(Modifier.fillMaxSize().padding(horizontal = 22.dp * d.scale, vertical = d.space4)) {
    WidgetHeader("Y Combinator · Hacker News")
    Spacer(Modifier.height(d.space2))
    stories.forEachIndexed { index, story ->
      Row(Modifier.weight(1f), verticalAlignment = Alignment.CenterVertically) {
        Text("%02d".format(index + 1), style = LauncherTextStyles.metadata, color = SpeedRed)
        Spacer(Modifier.width(d.space3))
        Text(story, style = LauncherTextStyles.body, fontSize = 13.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
      }
    }
  }
}

@Composable
private fun MiniWeatherWidget() {
  val d = LocalLauncherDimens.current
  Column(Modifier.fillMaxSize().padding(d.space4)) {
    WidgetHeader("Weather")
    Row(Modifier.weight(1f), verticalAlignment = Alignment.CenterVertically) {
      Text("☼", color = TextSecondary, fontSize = 40.sp)
      Spacer(Modifier.width(d.space2))
      Text("22°", color = TextPrimary, fontFamily = DisplayFontFamily, fontWeight = FontWeight.Bold, fontSize = 42.sp)
    }
    Text("London · Partly cloudy", style = LauncherTextStyles.metadata, maxLines = 2, lineHeight = 13.sp)
  }
}

@Composable
private fun MiniClockWidget(clock: ClockSnapshot?) {
  val d = LocalLauncherDimens.current
  Column(Modifier.fillMaxSize().padding(d.space4)) {
    WidgetHeader("Clock")
    Spacer(Modifier.weight(1f))
    Row(verticalAlignment = Alignment.Top) {
      Text(clock?.time ?: "--:--", color = TextPrimary, fontFamily = DisplayFontFamily, fontWeight = FontWeight.Bold, fontSize = 32.sp, maxLines = 1)
      Text(clock?.seconds ?: "00", style = LauncherTextStyles.metadata, color = SpeedRed)
    }
    Text(clock?.weekday ?: "Local time", style = LauncherTextStyles.metadata, maxLines = 1)
    Spacer(Modifier.weight(1f))
  }
}

@Composable
private fun MiniDateWidget(clock: ClockSnapshot?) {
  val d = LocalLauncherDimens.current
  val day = clock?.shortDate?.substringAfterLast(' ') ?: "1"
  Column(Modifier.fillMaxSize().padding(d.space4)) {
    WidgetHeader("Date")
    Spacer(Modifier.weight(1f))
    Text(day, color = TextPrimary, fontFamily = DisplayFontFamily, fontWeight = FontWeight.Bold, fontSize = 52.sp, lineHeight = 52.sp)
    Text(clock?.shortDate?.substringBeforeLast(' ') ?: "Today", style = LauncherTextStyles.metadata, maxLines = 1, overflow = TextOverflow.Ellipsis)
    Spacer(Modifier.weight(1f))
  }
}

@Composable
private fun MiniMusicWidget() {
  val d = LocalLauncherDimens.current
  Column(Modifier.fillMaxSize().padding(d.space4)) {
    WidgetHeader("Now playing")
    Text("♫", color = SpeedRed, fontSize = 38.sp, modifier = Modifier.weight(1f))
    Text("Nightcall", color = TextPrimary, fontFamily = DisplayFontFamily, fontWeight = FontWeight.Bold, fontSize = 18.sp, maxLines = 1)
    Text("Kavinsky", style = LauncherTextStyles.metadata, maxLines = 1)
  }
}
