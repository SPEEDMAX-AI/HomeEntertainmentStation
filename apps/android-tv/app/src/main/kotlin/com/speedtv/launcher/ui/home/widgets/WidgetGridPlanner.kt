package com.speedtv.launcher.ui.home.widgets

import com.speedtv.launcher.data.WidgetId

data class WidgetPlacement(
  val id: WidgetId,
  val column: Int,
  val row: Int,
  val columnSpan: Int,
  val rowSpan: Int,
)

data class WidgetGridPlan(
  val placements: List<WidgetPlacement>,
  val rowCount: Int,
)

object WidgetGridPlanner {
  const val COLUMNS = 8

  fun plan(ids: List<WidgetId>): WidgetGridPlan {
    val occupied = mutableListOf<BooleanArray>()
    fun ensureRows(count: Int) {
      while (occupied.size < count) occupied += BooleanArray(COLUMNS)
    }
    fun fits(column: Int, row: Int, width: Int, height: Int): Boolean {
      if (column < 0 || column + width > COLUMNS) return false
      ensureRows(row + height)
      return (row until row + height).all { r ->
        (column until column + width).all { c -> !occupied[r][c] }
      }
    }
    val placements = ids.map { id ->
      var placed: WidgetPlacement? = null
      var row = 0
      while (placed == null) {
        ensureRows(row + id.rowSpan)
        for (column in 0..COLUMNS - id.columnSpan) {
          if (fits(column, row, id.columnSpan, id.rowSpan)) {
            placed = WidgetPlacement(id, column, row, id.columnSpan, id.rowSpan)
            break
          }
        }
        if (placed == null) row++
      }
      val placement = requireNotNull(placed)
      for (r in placement.row until placement.row + placement.rowSpan) {
        for (c in placement.column until placement.column + placement.columnSpan) occupied[r][c] = true
      }
      placement
    }
    return WidgetGridPlan(placements, occupied.size)
  }
}

fun planWidgetGrid(ids: List<WidgetId>): WidgetGridPlan = WidgetGridPlanner.plan(ids)
