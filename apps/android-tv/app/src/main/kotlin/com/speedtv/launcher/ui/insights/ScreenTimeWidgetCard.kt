package com.speedtv.launcher.ui.insights

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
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
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.speedtv.launcher.ui.components.dottedFocusBorder
import com.speedtv.launcher.ui.theme.DisplayFontFamily
import com.speedtv.launcher.ui.theme.FocusIvory
import com.speedtv.launcher.ui.theme.IdleDottedBorder
import com.speedtv.launcher.ui.theme.LauncherDimens
import com.speedtv.launcher.ui.theme.LauncherTextStyles
import com.speedtv.launcher.ui.theme.LocalLauncherDimens
import com.speedtv.launcher.ui.theme.RaisedSurface
import com.speedtv.launcher.ui.theme.SpeedRed
import com.speedtv.launcher.ui.theme.TextMuted
import com.speedtv.launcher.ui.theme.TextPrimary
import com.speedtv.launcher.ui.theme.TextSecondary
import com.speedtv.launcher.ui.theme.WidgetSurface

private val SparklinePlaceholderLabels = listOf("M", "T", "W", "T", "F", "S", "S")

/**
 * Compact, focus-aware Screens & Time widget card sized for one launcher widget row
 * (`LocalLauncherDimens.widgetRow`, 188dp at reference scale). The parent supplies sizing and
 * focus handling through [modifier]; [focused] swaps the idle dotted outline for the ivory one
 * and lifts the surface one step. Clicking (D-pad center / tap) invokes [onOpen].
 *
 * States: loading ([insights] == null), Usage Access missing (`!hasPermission`) with an
 * "Enable Usage Access" prompt, and the regular body with today's total in Doto plus a 7-day
 * sparkline whose only colour accent is today's red bar.
 */
@Composable
fun ScreenTimeWidgetCard(
  insights: UsageInsights?,
  onOpen: () -> Unit,
  modifier: Modifier = Modifier,
  focused: Boolean = false,
) {
  val d = LocalLauncherDimens.current
  val shape = RoundedCornerShape(d.widgetRadius)
  val interactionSource = remember { MutableInteractionSource() }
  val accessibleLabel = when {
    insights == null -> "Screen time, loading"
    !insights.hasPermission -> "Screen time, enable usage access"
    else -> "Screen time, ${formatUsageDurationWithMinutes(insights.todayTotalMs)} today. Open insights"
  }
  Box(
    modifier
      .fillMaxWidth()
      .defaultMinSize(minHeight = d.widgetRow)
      .clip(shape)
      .background(if (focused) RaisedSurface else WidgetSurface)
      .dottedFocusBorder(
        visible = true,
        color = if (focused) TextPrimary else IdleDottedBorder,
        cornerRadius = d.widgetRadius,
        dotDiameter = (if (focused) 2.5f else 1f).dp * d.scale,
        inset = 2.dp * d.scale,
      )
      .semantics { contentDescription = accessibleLabel }
      .clickable(
        interactionSource = interactionSource,
        indication = null,
        role = Role.Button,
        onClick = onOpen,
      ),
  ) {
    when {
      insights == null -> WidgetLoading(d)
      !insights.hasPermission -> WidgetPermissionPrompt(d)
      else -> WidgetUsageBody(insights, d)
    }
  }
}

@Composable
private fun WidgetHeader() {
  val d = LocalLauncherDimens.current
  Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
    Text(
      text = "SCREEN TIME",
      style = LauncherTextStyles.metadata.copy(letterSpacing = 1.6.sp),
      color = TextSecondary,
      maxLines = 1,
      overflow = TextOverflow.Ellipsis,
      modifier = Modifier.weight(1f),
    )
    Spacer(Modifier.width(d.space2))
    Box(Modifier.size(4.dp * d.scale).clip(CircleShape).background(SpeedRed))
  }
}

@Composable
private fun WidgetUsageBody(insights: UsageInsights, d: LauncherDimens) {
  Column(
    Modifier
      .fillMaxWidth()
      .height(d.widgetRow)
      .padding(horizontal = 20.dp * d.scale, vertical = d.space4),
  ) {
    WidgetHeader()
    Spacer(Modifier.height(d.space2))
    Row(Modifier.fillMaxWidth().weight(1f), verticalAlignment = Alignment.CenterVertically) {
      Column(Modifier.weight(0.45f)) {
        Text(
          text = formatUsageDurationWithMinutes(insights.todayTotalMs),
          color = TextPrimary,
          fontFamily = DisplayFontFamily,
          fontWeight = FontWeight.Bold,
          fontSize = 25.sp,
          lineHeight = 29.sp,
          maxLines = 1,
          softWrap = false,
          overflow = TextOverflow.Clip,
        )
        Spacer(Modifier.height(2.dp * d.scale))
        Text("today", style = LauncherTextStyles.metadata, color = TextMuted, maxLines = 1)
      }
      Spacer(Modifier.width(d.space3))
      WeeklySparkline(
        days = insights.last7Days,
        modifier = Modifier.weight(0.55f),
      )
    }
    Spacer(Modifier.height(d.space2))
    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
      Text("Open insights", style = LauncherTextStyles.metadata, color = TextSecondary, maxLines = 1)
      Text("→", style = LauncherTextStyles.metadata, color = FocusIvory, maxLines = 1)
    }
  }
}

/**
 * Small monochrome 7-day bar sparkline. Bars are scaled to the busiest day; today (last bar)
 * is the single SpeedRed accent, other days are FocusIvory at low alpha (peak day slightly
 * brighter). Weekday initials sit under each bar.
 */
@Composable
private fun WeeklySparkline(days: List<DayUsage>, modifier: Modifier = Modifier) {
  val d = LocalLauncherDimens.current
  val window = remember(days) {
    val recent = days.takeLast(UsageInsights.HISTORY_DAYS)
    if (recent.size == UsageInsights.HISTORY_DAYS) {
      recent
    } else {
      List(UsageInsights.HISTORY_DAYS - recent.size) { DayUsage("", 0L, 0L) } + recent
    }
  }
  val labels = remember(days) {
    val recent = days.takeLast(UsageInsights.HISTORY_DAYS)
    if (recent.size == UsageInsights.HISTORY_DAYS) {
      recent.map { it.label.take(1).uppercase() }
    } else {
      SparklinePlaceholderLabels.drop(SparklinePlaceholderLabels.size - recent.size) +
        recent.map { it.label.take(1).uppercase() }
    }
  }
  val maxMs = window.maxOfOrNull { it.totalMs } ?: 0L
  val peakOtherMs = window.dropLast(1).maxOfOrNull { it.totalMs } ?: 0L
  val description = buildString {
    append("7 day screen time: ")
    append(window.joinToString(", ") { day -> "${day.label.ifBlank { "day" }} ${formatUsageDuration(day.totalMs)}" })
  }

  Column(modifier.semantics { contentDescription = description }) {
    Row(
      modifier = Modifier
        .fillMaxWidth()
        .height(58.dp * d.scale),
      horizontalArrangement = Arrangement.spacedBy(4.dp * d.scale),
      verticalAlignment = Alignment.Bottom,
    ) {
      window.forEachIndexed { index, day ->
        val isToday = index == window.lastIndex
        val fraction = when {
          maxMs <= 0L -> 0.05f
          day.totalMs <= 0L -> 0.05f
          else -> (day.totalMs.toFloat() / maxMs.toFloat()).coerceIn(0.1f, 1f)
        }
        val barColor = when {
          isToday -> SpeedRed
          day.totalMs > 0L && day.totalMs == peakOtherMs -> FocusIvory.copy(alpha = 0.62f)
          else -> FocusIvory.copy(alpha = 0.28f)
        }
        Box(
          modifier = Modifier
            .weight(1f)
            .fillMaxHeight(),
          contentAlignment = Alignment.BottomCenter,
        ) {
          Box(
            Modifier
              .fillMaxWidth()
              .fillMaxHeight(fraction)
              .clip(RoundedCornerShape(2.dp * d.scale))
              .background(barColor),
          )
        }
      }
    }
    Spacer(Modifier.height(4.dp * d.scale))
    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(4.dp * d.scale)) {
      labels.forEachIndexed { index, label ->
        val isToday = index == labels.lastIndex
        Text(
          text = label,
          style = LauncherTextStyles.metadata,
          fontSize = 9.sp,
          lineHeight = 10.sp,
          color = if (isToday) TextPrimary else TextMuted,
          maxLines = 1,
          modifier = Modifier.weight(1f),
        )
      }
    }
  }
}

@Composable
private fun WidgetPermissionPrompt(d: LauncherDimens) {
  Column(
    Modifier
      .fillMaxWidth()
      .height(d.widgetRow)
      .padding(horizontal = 20.dp * d.scale, vertical = d.space4),
  ) {
    WidgetHeader()
    Spacer(Modifier.weight(1f))
    Text(
      text = "Usage access needed",
      color = TextPrimary,
      fontFamily = DisplayFontFamily,
      fontWeight = FontWeight.Bold,
      fontSize = 22.sp,
      lineHeight = 26.sp,
      maxLines = 1,
      overflow = TextOverflow.Ellipsis,
    )
    Spacer(Modifier.height(2.dp * d.scale))
    Text(
      text = "See daily screen time and your top apps on this TV.",
      style = LauncherTextStyles.body,
      fontSize = 12.sp,
      lineHeight = 16.sp,
      color = TextSecondary,
      maxLines = 2,
      overflow = TextOverflow.Ellipsis,
    )
    Spacer(Modifier.weight(1f))
    Row(verticalAlignment = Alignment.CenterVertically) {
      Text("Enable Usage Access", style = LauncherTextStyles.metadata, color = FocusIvory, maxLines = 1)
      Spacer(Modifier.width(d.space1))
      Text("→", style = LauncherTextStyles.metadata, color = SpeedRed, maxLines = 1)
    }
  }
}

@Composable
private fun WidgetLoading(d: LauncherDimens) {
  Column(
    Modifier
      .fillMaxWidth()
      .height(d.widgetRow)
      .padding(horizontal = 20.dp * d.scale, vertical = d.space4),
  ) {
    WidgetHeader()
    Spacer(Modifier.weight(1f))
    Text(
      text = "—",
      color = TextPrimary.copy(alpha = 0.55f),
      fontFamily = DisplayFontFamily,
      fontWeight = FontWeight.Bold,
      fontSize = 28.sp,
      lineHeight = 32.sp,
      maxLines = 1,
    )
    Text("Measuring screen time…", style = LauncherTextStyles.metadata, color = TextMuted, maxLines = 1)
    Spacer(Modifier.weight(1f))
  }
}
