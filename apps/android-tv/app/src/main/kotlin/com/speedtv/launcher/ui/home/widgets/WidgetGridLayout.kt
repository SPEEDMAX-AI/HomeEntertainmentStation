package com.speedtv.launcher.ui.home.widgets

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Constraints
import com.speedtv.launcher.ui.theme.LocalLauncherDimens

@Composable
fun WidgetGridLayout(
  placements: List<WidgetPlacement>,
  modifier: Modifier = Modifier,
  content: @Composable () -> Unit,
) {
  val d = LocalLauncherDimens.current
  val density = LocalDensity.current
  val gapX = with(density) { d.widgetHorizontalGap.roundToPx() }
  val gapY = with(density) { d.widgetVerticalGap.roundToPx() }
  val rowHeight = with(density) { d.widgetRow.roundToPx() }
  Layout(content = content, modifier = modifier) { measurables, constraints ->
    val width = constraints.maxWidth
    val available = (width - gapX * 7).coerceAtLeast(8)
    val base = available / 8
    val remainder = available % 8
    val columnWidths = IntArray(8) { base + if (it < remainder) 1 else 0 }
    fun x(column: Int) = (0 until column).sumOf { columnWidths[it] + gapX }
    fun spanWidth(column: Int, span: Int) =
      (column until column + span).sumOf { columnWidths[it] } + gapX * (span - 1)
    val rows = placements.maxOfOrNull { it.row + it.rowSpan } ?: 0
    val height = if (rows == 0) 0 else rows * rowHeight + (rows - 1) * gapY
    val placeables = measurables.mapIndexed { index, measurable ->
      val placement = placements[index]
      measurable.measure(
        Constraints.fixed(
          spanWidth(placement.column, placement.columnSpan),
          placement.rowSpan * rowHeight + (placement.rowSpan - 1) * gapY,
        ),
      )
    }
    layout(width, height.coerceIn(constraints.minHeight, constraints.maxHeight)) {
      placeables.forEachIndexed { index, placeable ->
        val placement = placements[index]
        placeable.place(x(placement.column), placement.row * (rowHeight + gapY))
      }
    }
  }
}
