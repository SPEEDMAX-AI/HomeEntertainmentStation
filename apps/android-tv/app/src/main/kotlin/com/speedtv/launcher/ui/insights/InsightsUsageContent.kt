package com.speedtv.launcher.ui.insights

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.speedtv.launcher.ui.theme.DisplayFontFamily
import com.speedtv.launcher.ui.theme.FocusIvory
import com.speedtv.launcher.ui.theme.LauncherDimens
import com.speedtv.launcher.ui.theme.LauncherTextStyles
import com.speedtv.launcher.ui.theme.LocalLauncherDimens
import com.speedtv.launcher.ui.theme.Outline
import com.speedtv.launcher.ui.theme.RaisedSurface
import com.speedtv.launcher.ui.theme.SpeedRed
import com.speedtv.launcher.ui.theme.TextMuted
import com.speedtv.launcher.ui.theme.TextPrimary
import com.speedtv.launcher.ui.theme.TextSecondary
import java.util.Calendar
import java.util.Locale

/**
 * Full-screen presentational content for the Usage insights overlay/screen.
 *
 * Renders three states based on [insights]:
 * - `null`: loading ("Measuring screen timeâ€¦")
 * - `hasPermission == false`: Usage Access explanation and where to enable it
 * - otherwise: header with "Usage" and today's total in Doto, a 24-bar hourly chart for today
 *   (thin monochrome bars, SpeedRed on the peak hour), a 7-day bar chart (SpeedRed on today)
 *   and a two-column "Top apps today" list with resolved labels and durations.
 *
 * Pure presentation: no navigation, no focus handling, no state ownership. The parent decides
 * how to host it (overlay, screen, focus trap) and supplies sizing through [modifier].
 */
@Composable
fun InsightsUsageContent(
  insights: UsageInsights?,
  modifier: Modifier = Modifier,
) {
  val d = LocalLauncherDimens.current
  Column(
    modifier
      .fillMaxSize()
      .padding(horizontal = d.space8, vertical = d.space6),
  ) {
    InsightsHeader(insights, d)
    Spacer(Modifier.height(d.space5))
    when {
      insights == null -> InsightsMessageState(
        symbol = "â€¦",
        title = "Measuring screen time",
        body = "Reading the last 7 days of app activity on this TV. This only takes a moment.",
        hint = null,
        modifier = Modifier.fillMaxWidth().weight(1f),
      )
      !insights.hasPermission -> InsightsMessageState(
        symbol = "!",
        title = "Usage access needed",
        body = "Speed TV needs Usage Access to measure screen time and show your top apps. " +
          "Your usage data stays on this device.",
        hint = "Settings â€º Apps â€º Special app access â€º Usage access",
        modifier = Modifier.fillMaxWidth().weight(1f),
      )
      else -> UsageBody(insights, d)
    }
  }
}

@Composable
private fun InsightsHeader(insights: UsageInsights?, d: LauncherDimens) {
  Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.Bottom) {
    Column(Modifier.weight(1f)) {
      Row(verticalAlignment = Alignment.CenterVertically) {
        Text("Usage", style = LauncherTextStyles.panelTitle, color = TextPrimary, maxLines = 1)
        Spacer(Modifier.width(d.space3))
        Box(Modifier.size(8.dp * d.scale).clip(CircleShape).background(SpeedRed))
      }
      Text(
        text = "Screen time on this TV Â· last 7 days Â· local time",
        style = LauncherTextStyles.metadata,
        color = TextMuted,
        maxLines = 1,
        overflow = TextOverflow.Ellipsis,
      )
    }
    if (insights != null && insights.hasPermission) {
      Spacer(Modifier.width(d.space6))
      Column(horizontalAlignment = Alignment.End) {
        Text(
          text = formatUsageDurationWithMinutes(insights.todayTotalMs),
          color = TextPrimary,
          fontFamily = DisplayFontFamily,
          fontWeight = FontWeight.Bold,
          fontSize = 40.sp,
          lineHeight = 44.sp,
          maxLines = 1,
          softWrap = false,
        )
        Text(
          text = "TODAY",
          style = LauncherTextStyles.metadata.copy(letterSpacing = 1.6.sp),
          color = TextSecondary,
          maxLines = 1,
        )
      }
    }
  }
}

@Composable
private fun ColumnScope.UsageBody(insights: UsageInsights, d: LauncherDimens) {
  val hourly = remember(insights.hourlyTodayMs) {
    val raw = insights.hourlyTodayMs
    List(UsageInsights.HOURS_PER_DAY) { hour -> raw.getOrElse(hour) { 0L }.coerceAtLeast(0L) }
  }
  val currentHour = remember { Calendar.getInstance().get(Calendar.HOUR_OF_DAY).coerceIn(0, 23) }
  val days = remember(insights.last7Days) { lastSevenDays(insights.last7Days) }

  // Single compact row: hourly chart, 7-day chart and top apps as siblings.
  Row(Modifier.fillMaxWidth().weight(1f)) {
    HourlyPanel(
      hourly = hourly,
      currentHour = currentHour,
      modifier = Modifier.weight(1.45f).fillMaxHeight(),
    )
    Spacer(Modifier.width(d.space4))
    WeeklyPanel(
      days = days,
      modifier = Modifier.weight(1f).fillMaxHeight(),
    )
    Spacer(Modifier.width(d.space4))
    TopAppsPanel(
      apps = insights.topApps,
      columns = 1,
      modifier = Modifier.weight(1.15f).fillMaxHeight(),
    )
  }
}

/** Pads/trims any daily list to exactly 7 entries (oldest first, today last). */
private fun lastSevenDays(days: List<DayUsage>): List<DayUsage> {
  val recent = days.takeLast(UsageInsights.HISTORY_DAYS)
  if (recent.size == UsageInsights.HISTORY_DAYS) return recent
  val placeholder = listOf("M", "T", "W", "T", "F", "S", "S")
  val padding = UsageInsights.HISTORY_DAYS - recent.size
  return List(padding) { index -> DayUsage(placeholder[index], 0L, 0L) } + recent
}

@Composable
private fun InsightPanel(
  modifier: Modifier = Modifier,
  content: @Composable ColumnScope.() -> Unit,
) {
  val d = LocalLauncherDimens.current
  Column(
    modifier
      .clip(RoundedCornerShape(d.widgetRadius))
      .background(RaisedSurface)
      .padding(d.space4),
    content = content,
  )
}

@Composable
private fun PanelHeader(title: String, trailing: String?) {
  val d = LocalLauncherDimens.current
  Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
    Text(
      text = title,
      style = LauncherTextStyles.metadata.copy(letterSpacing = 1.6.sp),
      color = TextSecondary,
      maxLines = 1,
      modifier = Modifier.weight(1f),
    )
    if (trailing != null) {
      Spacer(Modifier.width(d.space2))
      Text(
        text = trailing,
        style = LauncherTextStyles.metadata,
        fontSize = 10.sp,
        lineHeight = 12.sp,
        color = FocusIvory,
        maxLines = 1,
      )
    }
  }
}

@Composable
private fun HourlyPanel(
  hourly: List<Long>,
  currentHour: Int,
  modifier: Modifier = Modifier,
) {
  val d = LocalLauncherDimens.current
  val maxMs = hourly.maxOrNull() ?: 0L
  val hasUsage = maxMs > 0L
  // Red accent sits on the busiest hour; when nothing is recorded yet it rests on "now".
  val accentHour = if (hasUsage) hourly.indexOf(maxMs) else currentHour
  val trailing = if (hasUsage) {
    "PEAK ${String.format(Locale.US, "%02d", accentHour)}:00 Â· ${formatUsageDuration(maxMs)}"
  } else {
    "NO USAGE YET"
  }
  val description = if (hasUsage) {
    "Hourly usage for today, 24 bars. Peak ${formatUsageDurationWithMinutes(maxMs)} at " +
      "${String.format(Locale.US, "%02d", accentHour)}:00."
  } else {
    "Hourly usage for today, 24 bars. No usage recorded yet."
  }

  InsightPanel(modifier) {
    PanelHeader("TODAY BY HOUR", trailing)
    Spacer(Modifier.height(d.space3))
    Row(
      modifier = Modifier
        .fillMaxWidth()
        .weight(1f)
        .semantics { contentDescription = description },
      horizontalArrangement = Arrangement.spacedBy(4.dp * d.scale),
      verticalAlignment = Alignment.Bottom,
    ) {
      hourly.forEachIndexed { hour, ms ->
        val isAccent = hour == accentHour
        val barColor = when {
          isAccent -> SpeedRed
          ms > 0L -> FocusIvory.copy(alpha = 0.5f)
          else -> Outline.copy(alpha = 0.8f)
        }
        val fraction = if (ms > 0L && maxMs > 0L) {
          (ms.toFloat() / maxMs.toFloat()).coerceIn(0.03f, 1f)
        } else {
          0f
        }
        Box(
          modifier = Modifier
            .weight(1f)
            .fillMaxHeight(),
          contentAlignment = Alignment.BottomCenter,
        ) {
          if (fraction > 0f) {
            Box(
              Modifier
                .fillMaxWidth(0.5f)
                .fillMaxHeight(fraction)
                .clip(RoundedCornerShape(2.dp * d.scale))
                .background(barColor),
            )
          } else {
            // Zero hour: a short baseline stub keeps the rhythm of the chart.
            Box(
              Modifier
                .fillMaxWidth(0.5f)
                .height(2.dp * d.scale)
                .clip(RoundedCornerShape(1.dp * d.scale))
                .background(barColor),
            )
          }
        }
      }
    }
    Spacer(Modifier.height(d.space2))
    DashedBaseline()
    Spacer(Modifier.height(d.space2))
    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
      (0..21 step 3).forEach { hour ->
        Text(
          text = String.format(Locale.US, "%02d", hour),
          style = LauncherTextStyles.metadata,
          fontSize = 9.sp,
          lineHeight = 11.sp,
          color = TextMuted,
          maxLines = 1,
        )
      }
    }
  }
}

@Composable
private fun DashedBaseline(modifier: Modifier = Modifier) {
  Canvas(modifier.fillMaxWidth().height(2.dp)) {
    val stroke = 1.dp.toPx()
    drawLine(
      color = Outline.copy(alpha = 0.8f),
      start = Offset(0f, size.height / 2f),
      end = Offset(size.width, size.height / 2f),
      strokeWidth = stroke,
      pathEffect = PathEffect.dashPathEffect(floatArrayOf(2.dp.toPx(), 4.dp.toPx()), 0f),
    )
  }
}

@Composable
private fun WeeklyPanel(
  days: List<DayUsage>,
  modifier: Modifier = Modifier,
) {
  val d = LocalLauncherDimens.current
  val maxMs = days.maxOfOrNull { it.totalMs } ?: 0L
  val peakOtherMs = days.dropLast(1).maxOfOrNull { it.totalMs } ?: 0L
  val trailing = if (maxMs > 0L) "MAX ${formatUsageDuration(maxMs)}" else "NO USAGE"
  val description = buildString {
    append("Last 7 days screen time: ")
    append(days.joinToString(", ") { day -> "${day.label.ifBlank { "day" }} ${formatUsageDuration(day.totalMs)}" })
  }

  InsightPanel(modifier) {
    PanelHeader("LAST 7 DAYS", trailing)
    Spacer(Modifier.height(d.space3))
    Row(
      modifier = Modifier
        .fillMaxWidth()
        .weight(1f)
        .semantics { contentDescription = description },
      horizontalArrangement = Arrangement.spacedBy(6.dp * d.scale),
      verticalAlignment = Alignment.Bottom,
    ) {
      days.forEachIndexed { index, day ->
        val isToday = index == days.lastIndex
        val fraction = when {
          maxMs <= 0L || day.totalMs <= 0L -> 0.04f
          else -> (day.totalMs.toFloat() / maxMs.toFloat()).coerceIn(0.08f, 1f)
        }
        val barColor = when {
          isToday -> SpeedRed
          day.totalMs > 0L && day.totalMs == peakOtherMs -> FocusIvory.copy(alpha = 0.6f)
          else -> FocusIvory.copy(alpha = 0.3f)
        }
        Column(
          modifier = Modifier.weight(1f).fillMaxHeight(),
          horizontalAlignment = Alignment.CenterHorizontally,
        ) {
          Text(
            text = formatUsageDuration(day.totalMs),
            style = LauncherTextStyles.metadata,
            fontSize = 9.sp,
            lineHeight = 11.sp,
            color = if (isToday) TextPrimary else TextMuted,
            maxLines = 1,
            softWrap = false,
            overflow = TextOverflow.Clip,
          )
          Spacer(Modifier.height(4.dp * d.scale))
          Box(
            modifier = Modifier.fillMaxWidth().weight(1f),
            contentAlignment = Alignment.BottomCenter,
          ) {
            Box(
              Modifier
                .fillMaxWidth(0.6f)
                .fillMaxHeight(fraction)
                .clip(RoundedCornerShape(3.dp * d.scale))
                .background(barColor),
            )
          }
          Spacer(Modifier.height(d.space2))
          Text(
            text = day.label,
            style = LauncherTextStyles.metadata,
            fontSize = 10.sp,
            lineHeight = 12.sp,
            color = if (isToday) TextPrimary else TextSecondary,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
          )
        }
      }
    }
  }
}

@Composable
private fun TopAppsPanel(
  apps: List<AppUsage>,
  columns: Int = 2,
  modifier: Modifier = Modifier,
) {
  val d = LocalLauncherDimens.current
  InsightPanel(modifier) {
    PanelHeader(
      title = "TOP APPS TODAY",
      trailing = if (apps.isEmpty()) null else "${apps.size} APPS",
    )
    Spacer(Modifier.height(d.space2))
    if (apps.isEmpty()) {
      Box(
        modifier = Modifier.fillMaxWidth().weight(1f),
        contentAlignment = Alignment.CenterStart,
      ) {
        Text(
          text = "No app usage recorded yet today. Open an app and come back.",
          style = LauncherTextStyles.body,
          color = TextMuted,
        )
      }
    } else {
      val maxMs = apps.first().totalMs.coerceAtLeast(1L)
      Column(
        modifier = Modifier.fillMaxWidth().weight(1f),
        verticalArrangement = Arrangement.spacedBy(4.dp * d.scale),
      ) {
        val perRow = columns.coerceAtLeast(1)
        apps.chunked(perRow).forEachIndexed { rowIndex, rowApps ->
          Row(
            modifier = Modifier.fillMaxWidth().weight(1f),
            horizontalArrangement = Arrangement.spacedBy(d.space6),
          ) {
            rowApps.forEachIndexed { columnIndex, app ->
              TopAppRow(
                rank = rowIndex * perRow + columnIndex + 1,
                app = app,
                maxMs = maxMs,
                modifier = Modifier.weight(1f),
              )
            }
            repeat(perRow - rowApps.size) { Spacer(Modifier.weight(1f)) }
          }
        }
      }
    }
  }
}

@Composable
private fun TopAppRow(
  rank: Int,
  app: AppUsage,
  maxMs: Long,
  modifier: Modifier = Modifier,
) {
  val d = LocalLauncherDimens.current
  val fraction = (app.totalMs.toFloat() / maxMs.toFloat()).coerceIn(0.02f, 1f)
  Row(modifier, verticalAlignment = Alignment.CenterVertically) {
    Text(
      text = String.format(Locale.US, "%02d", rank),
      style = LauncherTextStyles.metadata,
      color = if (rank == 1) SpeedRed else TextMuted,
      maxLines = 1,
      modifier = Modifier.width(26.dp * d.scale),
    )
    Column(Modifier.weight(1f)) {
      Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
        Text(
          text = app.label,
          style = LauncherTextStyles.body,
          fontSize = 14.sp,
          lineHeight = 18.sp,
          color = TextPrimary,
          maxLines = 1,
          overflow = TextOverflow.Ellipsis,
          modifier = Modifier.weight(1f),
        )
        Spacer(Modifier.width(d.space2))
        Text(
          text = formatUsageDuration(app.totalMs),
          style = LauncherTextStyles.metadata,
          color = TextSecondary,
          maxLines = 1,
          softWrap = false,
        )
      }
      Spacer(Modifier.height(5.dp * d.scale))
      Box(
        Modifier
          .fillMaxWidth()
          .height(2.dp * d.scale)
          .clip(RoundedCornerShape(1.dp * d.scale))
          .background(Outline.copy(alpha = 0.45f)),
      ) {
        Box(
          Modifier
            .fillMaxWidth(fraction)
            .fillMaxHeight()
            .background(if (rank == 1) SpeedRed else FocusIvory.copy(alpha = 0.45f)),
        )
      }
    }
  }
}

@Composable
private fun InsightsMessageState(
  symbol: String,
  title: String,
  body: String,
  hint: String?,
  modifier: Modifier = Modifier,
) {
  val d = LocalLauncherDimens.current
  Box(
    modifier
      .clip(RoundedCornerShape(d.widgetRadius))
      .background(RaisedSurface)
      .padding(d.space8),
    contentAlignment = Alignment.Center,
  ) {
    Column(horizontalAlignment = Alignment.CenterHorizontally) {
      Text(
        text = symbol,
        color = SpeedRed,
        fontFamily = DisplayFontFamily,
        fontWeight = FontWeight.Bold,
        fontSize = 40.sp,
        lineHeight = 44.sp,
        maxLines = 1,
      )
      Spacer(Modifier.height(d.space3))
      Text(
        text = title,
        color = TextPrimary,
        fontFamily = DisplayFontFamily,
        fontWeight = FontWeight.Bold,
        fontSize = 32.sp,
        lineHeight = 38.sp,
        maxLines = 1,
        textAlign = TextAlign.Center,
      )
      Spacer(Modifier.height(d.space2))
      Text(
        text = body,
        style = LauncherTextStyles.body,
        color = TextSecondary,
        textAlign = TextAlign.Center,
        modifier = Modifier.widthIn(max = 560.dp * d.scale),
      )
      if (hint != null) {
        Spacer(Modifier.height(d.space5))
        Row(verticalAlignment = Alignment.CenterVertically) {
          Box(Modifier.size(6.dp * d.scale).clip(CircleShape).background(SpeedRed))
          Spacer(Modifier.width(d.space2))
          Text(
            text = hint,
            style = LauncherTextStyles.metadata.copy(letterSpacing = 1.2.sp),
            color = FocusIvory,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
          )
        }
      }
    }
  }
}
