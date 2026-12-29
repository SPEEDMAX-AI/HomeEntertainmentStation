package com.speedtv.launcher.ui

import com.speedtv.launcher.data.WidgetId
import com.speedtv.launcher.runtime.domain.WidgetLayoutCapabilities
import com.speedtv.launcher.ui.focus.FocusId
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Test

class WidgetMoveReducerTest {
  private val originalOrder = listOf(
    WidgetId.WEATHER,
    WidgetId.PHOTO_GALLERY,
    WidgetId.MINI_CLOCK,
    WidgetId.CALENDAR,
  )
  private val originalFocus = FocusId.WidgetChoice(WidgetId.PHOTO_GALLERY)

  private fun state(
    order: List<WidgetId> = originalOrder,
    focus: FocusId = originalFocus,
    capabilities: WidgetLayoutCapabilities = WidgetLayoutCapabilities(canReorder = true),
  ) = LauncherUiState(
    isReady = true,
    enabledWidgetIds = order,
    persistedWidgetIds = originalOrder,
    widgetLayoutRevision = 11L,
    widgetLayoutCapabilities = capabilities,
    widgetLayoutSave = WidgetLayoutSaveUi(LayoutSaveStatus.SAVED, generation = 7L),
    focusedId = focus,
    overlay = LauncherOverlay.WidgetPanel(FocusId.ToolbarWidgets),
  )

  private fun movingState(): LauncherUiState = WidgetMoveReducer.reduce(
    state(),
    LauncherAction.BeginWidgetMove(WidgetId.PHOTO_GALLERY, WidgetMoveTrigger.DPAD_RIGHT),
  )

  @Test
  fun `dpad right begins a session without changing displayed or persisted order`() {
    val initial = state()
    val result = WidgetMoveReducer.reduce(
      initial,
      LauncherAction.BeginWidgetMove(WidgetId.PHOTO_GALLERY, WidgetMoveTrigger.DPAD_RIGHT),
      pickupGeneration = 8L,
    )

    assertEquals(originalOrder, result.enabledWidgetIds)
    assertEquals(originalOrder, result.persistedWidgetIds)
    assertEquals(11L, result.widgetLayoutRevision)
    assertEquals(originalFocus, result.focusedId)
    assertEquals(
      WidgetMoveSession(
        draggedId = WidgetId.PHOTO_GALLERY,
        originalOrder = originalOrder,
        originalFocus = originalFocus,
        pickupGeneration = 8L,
      ),
      result.widgetMove,
    )
  }

  @Test
  fun `long center begins the same session and never toggles the dragged widget`() {
    val result = WidgetMoveReducer.reduce(
      state(),
      LauncherAction.BeginWidgetMove(WidgetId.PHOTO_GALLERY, WidgetMoveTrigger.LONG_CENTER),
    )

    assertEquals(WidgetId.PHOTO_GALLERY, result.widgetMove?.draggedId)
    assertEquals(originalOrder, result.enabledWidgetIds)
    assertEquals(originalOrder, result.persistedWidgetIds)
  }

  @Test
  fun `begin rejects every invalid focus overlay readiness and enabled state`() {
    val valid = state()
    val begin = LauncherAction.BeginWidgetMove(WidgetId.PHOTO_GALLERY, WidgetMoveTrigger.DPAD_RIGHT)
    val invalidStates = listOf(
      valid.copy(isReady = false),
      valid.copy(overlayClosing = true),
      valid.copy(overlay = LauncherOverlay.None),
      valid.copy(overlay = LauncherOverlay.AppLibrary),
      valid.copy(focusedId = FocusId.PanelClose),
      valid.copy(focusedId = FocusId.WidgetChoice(WidgetId.WEATHER)),
      valid.copy(enabledWidgetIds = originalOrder - WidgetId.PHOTO_GALLERY),
      valid.copy(widgetLayoutCapabilities = WidgetLayoutCapabilities(canReorder = false)),
      movingState(),
    )

    invalidStates.forEachIndexed { index, invalid ->
      assertSame("Invalid begin case $index must be a no-op", invalid, WidgetMoveReducer.reduce(invalid, begin))
    }
  }

  @Test
  fun `begin honors each pickup capability independently`() {
    val rightOff = state(
      capabilities = WidgetLayoutCapabilities(
        canReorder = true,
        supportsDpadRightPickup = false,
        supportsLongCenterPickup = true,
      ),
    )
    val longOff = state(
      capabilities = WidgetLayoutCapabilities(
        canReorder = true,
        supportsDpadRightPickup = true,
        supportsLongCenterPickup = false,
      ),
    )

    assertSame(
      rightOff,
      WidgetMoveReducer.reduce(
        rightOff,
        LauncherAction.BeginWidgetMove(WidgetId.PHOTO_GALLERY, WidgetMoveTrigger.DPAD_RIGHT),
      ),
    )
    assertSame(
      longOff,
      WidgetMoveReducer.reduce(
        longOff,
        LauncherAction.BeginWidgetMove(WidgetId.PHOTO_GALLERY, WidgetMoveTrigger.LONG_CENTER),
      ),
    )
    assertEquals(
      WidgetId.PHOTO_GALLERY,
      WidgetMoveReducer.reduce(
        rightOff,
        LauncherAction.BeginWidgetMove(WidgetId.PHOTO_GALLERY, WidgetMoveTrigger.LONG_CENTER),
      ).widgetMove?.draggedId,
    )
  }

  @Test
  fun `up and down swap exactly one enabled position and retain dragged focus`() {
    val moving = movingState()
    val down = WidgetMoveReducer.reduce(moving, LauncherAction.MoveWidget(1))
    assertEquals(
      listOf(WidgetId.WEATHER, WidgetId.MINI_CLOCK, WidgetId.PHOTO_GALLERY, WidgetId.CALENDAR),
      down.enabledWidgetIds,
    )
    assertEquals(originalFocus, down.focusedId)
    assertEquals(originalOrder, down.persistedWidgetIds)

    val up = WidgetMoveReducer.reduce(down, LauncherAction.MoveWidget(-1))
    assertEquals(originalOrder, up.enabledWidgetIds)
    assertEquals(originalFocus, up.focusedId)
    assertEquals(originalOrder, up.widgetMove?.originalOrder)
  }

  @Test
  fun `movement clamps at both ends and rejects non unit deltas`() {
    val moving = movingState()
    assertSame(moving, WidgetMoveReducer.reduce(moving, LauncherAction.MoveWidget(0)))
    assertSame(moving, WidgetMoveReducer.reduce(moving, LauncherAction.MoveWidget(2)))
    assertSame(moving, WidgetMoveReducer.reduce(moving, LauncherAction.MoveWidget(-2)))

    val atTop = WidgetMoveReducer.reduce(moving, LauncherAction.MoveWidget(-1))
    assertSame(atTop, WidgetMoveReducer.reduce(atTop, LauncherAction.MoveWidget(-1)))

    val atBottom = (1..3).fold(atTop) { current, _ ->
      WidgetMoveReducer.reduce(current, LauncherAction.MoveWidget(1))
    }
    val beyondBottom = WidgetMoveReducer.reduce(atBottom, LauncherAction.MoveWidget(1))
    assertEquals(WidgetId.PHOTO_GALLERY, atBottom.enabledWidgetIds.last())
    assertSame(atBottom, beyondBottom)
  }

  @Test
  fun `move is rejected after capability focus or overlay becomes invalid`() {
    val moving = movingState()
    val invalidStates = listOf(
      moving.copy(overlayClosing = true),
      moving.copy(overlay = LauncherOverlay.None),
      moving.copy(focusedId = FocusId.WidgetChoice(WidgetId.WEATHER)),
      moving.copy(widgetLayoutCapabilities = WidgetLayoutCapabilities(canReorder = false)),
      moving.copy(enabledWidgetIds = originalOrder - WidgetId.PHOTO_GALLERY),
    )

    invalidStates.forEachIndexed { index, invalid ->
      assertSame("Invalid move case $index must be a no-op", invalid, WidgetMoveReducer.reduce(invalid, LauncherAction.MoveWidget(1)))
    }
    val idle = state()
    assertSame(idle, WidgetMoveReducer.reduce(idle, LauncherAction.MoveWidget(1)))
  }

  @Test
  fun `drop keeps the draft and clears only the move session`() {
    val moved = WidgetMoveReducer.reduce(movingState(), LauncherAction.MoveWidget(1))
    val draft = moved.enabledWidgetIds
    val result = WidgetMoveReducer.reduce(moved, LauncherAction.DropWidget)

    assertNull(result.widgetMove)
    assertEquals(draft, result.enabledWidgetIds)
    assertEquals(originalOrder, result.persistedWidgetIds)
    assertEquals(11L, result.widgetLayoutRevision)
    assertEquals(LayoutSaveStatus.SAVED, result.widgetLayoutSave.status)
    assertEquals(originalFocus, result.focusedId)
    val idle = state()
    assertSame(idle, WidgetMoveReducer.reduce(idle, LauncherAction.DropWidget))
  }

  @Test
  fun `cancel restores pickup order and focus without closing the panel`() {
    val moved = WidgetMoveReducer.reduce(movingState(), LauncherAction.MoveWidget(1))
    val result = WidgetMoveReducer.reduce(moved, LauncherAction.CancelWidgetMove)

    assertNull(result.widgetMove)
    assertEquals(originalOrder, result.enabledWidgetIds)
    assertEquals(originalOrder, result.persistedWidgetIds)
    assertEquals(originalFocus, result.focusedId)
    assertEquals(LauncherOverlay.WidgetPanel(FocusId.ToolbarWidgets), result.overlay)
    val idle = state()
    assertSame(idle, WidgetMoveReducer.reduce(idle, LauncherAction.CancelWidgetMove))
  }

  @Test
  fun `unrelated actions are pure no ops`() {
    val moving = movingState()
    assertSame(moving, WidgetMoveReducer.reduce(moving, LauncherAction.ToggleWidget(WidgetId.WEATHER)))
    assertSame(moving, WidgetMoveReducer.reduce(moving, LauncherAction.CloseOverlay))
    assertSame(moving, WidgetMoveReducer.reduce(moving, LauncherAction.OpenAppLibrary))
  }
}
