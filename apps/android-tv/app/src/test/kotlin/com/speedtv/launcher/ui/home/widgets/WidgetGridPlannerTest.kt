package com.speedtv.launcher.ui.home.widgets

import com.speedtv.launcher.data.WidgetId
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class WidgetGridPlannerTest {
  private fun placement(plan: WidgetGridPlan, id: WidgetId): WidgetPlacement =
    plan.placements.single { it.id == id }

  private fun assertPlacement(
    plan: WidgetGridPlan,
    id: WidgetId,
    column: Int,
    row: Int,
    columnSpan: Int = id.columnSpan,
    rowSpan: Int = id.rowSpan,
  ) {
    assertEquals(WidgetPlacement(id, column, row, columnSpan, rowSpan), placement(plan, id))
  }

  private fun overlaps(a: WidgetPlacement, b: WidgetPlacement): Boolean =
    a.column < b.column + b.columnSpan &&
      a.column + a.columnSpan > b.column &&
      a.row < b.row + b.rowSpan &&
      a.row + a.rowSpan > b.row

  private fun assertValidLayout(plan: WidgetGridPlan) {
    assertEquals(plan.placements.size, plan.placements.map { it.id }.distinct().size)
    plan.placements.forEach { item ->
      assertTrue("${item.id} column span", item.columnSpan > 0)
      assertTrue("${item.id} row span", item.rowSpan > 0)
      assertTrue("${item.id} starts inside grid", item.column >= 0 && item.row >= 0)
      assertTrue("${item.id} ends inside eight columns", item.column + item.columnSpan <= 8)
      assertEquals("${item.id} definition column span", item.id.columnSpan, item.columnSpan)
      assertEquals("${item.id} definition row span", item.id.rowSpan, item.rowSpan)
    }
    plan.placements.forEachIndexed { index, item ->
      plan.placements.drop(index + 1).forEach { other ->
        assertFalse("${item.id} overlaps ${other.id}: $item / $other", overlaps(item, other))
      }
    }
    val occupiedRows = plan.placements.maxOfOrNull { it.row + it.rowSpan } ?: 0
    assertEquals(occupiedRows, plan.rowCount)
  }

  @Test
  fun `empty board has no placements or rows`() {
    assertEquals(WidgetGridPlan(emptyList(), 0), WidgetGridPlanner.plan(emptyList()))
    assertEquals(WidgetGridPlanner.plan(emptyList()), planWidgetGrid(emptyList()))
  }

  @Test
  fun `standard and mini widgets use their required spans`() {
    val standard = WidgetGridPlanner.plan(listOf(WidgetId.WEATHER))
    assertPlacement(standard, WidgetId.WEATHER, column = 0, row = 0, columnSpan = 2, rowSpan = 1)
    assertEquals(1, standard.rowCount)

    val minis = WidgetGridPlanner.plan(
      listOf(WidgetId.MINI_WEATHER, WidgetId.MINI_CLOCK, WidgetId.MINI_DATE, WidgetId.MINI_MUSIC),
    )
    minis.placements.forEachIndexed { index, item ->
      assertEquals(WidgetPlacement(item.id, index, 0, 1, 1), item)
    }
    assertEquals(1, minis.rowCount)
    assertValidLayout(minis)
  }

  @Test
  fun `gallery spans four columns and occupies two complete rows`() {
    val plan = WidgetGridPlanner.plan(
      listOf(WidgetId.PHOTO_GALLERY, WidgetId.WEATHER, WidgetId.MINI_CLOCK),
    )
    assertPlacement(plan, WidgetId.PHOTO_GALLERY, column = 0, row = 0, columnSpan = 4, rowSpan = 2)
    assertPlacement(plan, WidgetId.WEATHER, column = 4, row = 0, columnSpan = 2, rowSpan = 1)
    assertPlacement(plan, WidgetId.MINI_CLOCK, column = 6, row = 0, columnSpan = 1, rowSpan = 1)
    assertEquals(2, plan.rowCount)
    assertValidLayout(plan)
  }

  @Test
  fun `later mini backfills the first earlier hole using row dense packing`() {
    val plan = WidgetGridPlanner.plan(
      listOf(
        WidgetId.PHOTO_GALLERY,
        WidgetId.WEATHER,
        WidgetId.MINI_WEATHER,
        WidgetId.MINI_CLOCK,
        WidgetId.MINI_DATE,
      ),
    )
    assertPlacement(plan, WidgetId.MINI_WEATHER, column = 6, row = 0)
    assertPlacement(plan, WidgetId.MINI_CLOCK, column = 7, row = 0)
    // Columns 4..7 in row 1 are earlier holes; the mini must not append at row 2.
    assertPlacement(plan, WidgetId.MINI_DATE, column = 4, row = 1)
    assertEquals(2, plan.rowCount)
    assertValidLayout(plan)
  }

  @Test
  fun `all twelve widgets match deterministic first fit placement`() {
    val plan = WidgetGridPlanner.plan(WidgetId.entries)
    assertEquals(12, plan.placements.size)
    assertEquals(WidgetId.entries.toList(), plan.placements.map { it.id })

    val expectedColumns = listOf(0, 2, 4, 6, 0, 2, 4)
    WidgetId.entries.take(7).forEachIndexed { index, id ->
      assertPlacement(plan, id, expectedColumns[index], row = index / 4, columnSpan = 2)
    }
    assertPlacement(plan, WidgetId.MINI_WEATHER, column = 6, row = 1)
    assertPlacement(plan, WidgetId.MINI_CLOCK, column = 7, row = 1)
    assertPlacement(plan, WidgetId.MINI_DATE, column = 0, row = 2)
    assertPlacement(plan, WidgetId.MINI_MUSIC, column = 1, row = 2)
    assertPlacement(plan, WidgetId.PHOTO_GALLERY, column = 2, row = 2, columnSpan = 4, rowSpan = 2)
    assertEquals(4, plan.rowCount)
    assertEquals(plan, WidgetGridPlanner.plan(WidgetId.entries))
    assertValidLayout(plan)
  }

  @Test
  fun `enabled order drives packing while spans remain stable`() {
    val order = listOf(
      WidgetId.MINI_MUSIC,
      WidgetId.WEATHER,
      WidgetId.PHOTO_GALLERY,
      WidgetId.MINI_DATE,
      WidgetId.CALENDAR,
      WidgetId.MINI_CLOCK,
    )
    val first = WidgetGridPlanner.plan(order)
    val second = WidgetGridPlanner.plan(order)
    assertEquals(first, second)
    assertEquals(order, first.placements.map { it.id })
    assertPlacement(first, WidgetId.MINI_MUSIC, column = 0, row = 0)
    assertPlacement(first, WidgetId.WEATHER, column = 1, row = 0, columnSpan = 2)
    assertPlacement(first, WidgetId.PHOTO_GALLERY, column = 3, row = 0, columnSpan = 4, rowSpan = 2)
    assertPlacement(first, WidgetId.MINI_DATE, column = 7, row = 0)
    assertPlacement(first, WidgetId.CALENDAR, column = 0, row = 1, columnSpan = 2)
    assertPlacement(first, WidgetId.MINI_CLOCK, column = 2, row = 1)
    assertValidLayout(first)
  }

  @Test
  fun `eight minis fill one row and the ninth starts the next`() {
    val ids = List(9) { WidgetId.MINI_WEATHER }
    val plan = WidgetGridPlanner.plan(ids)
    assertEquals(2, plan.rowCount)
    plan.placements.take(8).forEachIndexed { index, item ->
      assertEquals(index, item.column)
      assertEquals(0, item.row)
    }
    assertEquals(0, plan.placements.last().column)
    assertEquals(1, plan.placements.last().row)
    plan.placements.forEach { item ->
      assertTrue(item.column + item.columnSpan <= 8)
    }
  }

  @Test
  fun `every adjacent remote style swap of all widgets preserves a valid dense plan`() {
    val original = WidgetId.entries.toList()
    (0 until original.lastIndex).forEach { index ->
      val reordered = original.toMutableList().apply {
        val dragged = removeAt(index)
        add(index + 1, dragged)
      }
      val plan = WidgetGridPlanner.plan(reordered)

      assertEquals("Draft order at index $index", reordered, plan.placements.map { it.id })
      assertEquals("Widget IDs at index $index", original.toSet(), plan.placements.map { it.id }.toSet())
      assertValidLayout(plan)
      assertEquals(plan, WidgetGridPlanner.plan(reordered))
    }

    val reversed = original.reversed()
    val reversedPlan = WidgetGridPlanner.plan(reversed)
    assertEquals(reversed, reversedPlan.placements.map { it.id })
    assertValidLayout(reversedPlan)
  }

  @Test
  fun `mixed standards minis and gallery never overlap across multiple rows`() {
    val plan = WidgetGridPlanner.plan(
      listOf(
        WidgetId.WEATHER,
        WidgetId.PHOTO_GALLERY,
        WidgetId.CALENDAR,
        WidgetId.MINI_WEATHER,
        WidgetId.SECONDS_CLOCK,
        WidgetId.MINI_CLOCK,
        WidgetId.STOCKS,
        WidgetId.MINI_DATE,
        WidgetId.MINI_MUSIC,
      ),
    )
    assertValidLayout(plan)
    assertTrue(plan.rowCount >= 3)
  }
}
