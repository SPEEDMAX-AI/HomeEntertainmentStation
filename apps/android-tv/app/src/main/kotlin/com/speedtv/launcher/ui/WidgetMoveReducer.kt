package com.speedtv.launcher.ui

import com.speedtv.launcher.ui.focus.FocusId

/** Pure remote move-session transitions. Persistence is deliberately owned by the ViewModel. */
object WidgetMoveReducer {
  fun reduce(
    state: LauncherUiState,
    action: LauncherAction,
    pickupGeneration: Long = state.widgetLayoutSave.generation,
  ): LauncherUiState = when (action) {
    is LauncherAction.BeginWidgetMove -> begin(state, action, pickupGeneration)
    is LauncherAction.MoveWidget -> move(state, action.delta)
    LauncherAction.DropWidget -> drop(state)
    LauncherAction.CancelWidgetMove -> cancel(state)
    else -> state
  }

  private fun begin(
    state: LauncherUiState,
    action: LauncherAction.BeginWidgetMove,
    pickupGeneration: Long,
  ): LauncherUiState {
    val focus = state.focusedId as? FocusId.WidgetChoice ?: return state
    val triggerSupported = when (action.trigger) {
      WidgetMoveTrigger.DPAD_RIGHT -> state.widgetLayoutCapabilities.supportsDpadRightPickup
      WidgetMoveTrigger.LONG_CENTER -> state.widgetLayoutCapabilities.supportsLongCenterPickup
    }
    if (!state.isReady ||
      state.overlayClosing ||
      state.overlay !is LauncherOverlay.WidgetPanel ||
      state.widgetMove != null ||
      !state.widgetLayoutCapabilities.canReorder ||
      !triggerSupported ||
      focus.id != action.id ||
      action.id !in state.enabledWidgetIds
    ) {
      return state
    }
    return state.copy(
      focusedId = focus,
      widgetMove = WidgetMoveSession(
        draggedId = action.id,
        originalOrder = state.enabledWidgetIds,
        originalFocus = focus,
        pickupGeneration = pickupGeneration,
      ),
    )
  }

  private fun move(state: LauncherUiState, delta: Int): LauncherUiState {
    val session = state.widgetMove ?: return state
    if (delta != -1 && delta != 1) return state
    if (state.overlayClosing ||
      state.overlay !is LauncherOverlay.WidgetPanel ||
      state.focusedId != session.originalFocus ||
      !state.widgetLayoutCapabilities.canReorder
    ) {
      return state
    }
    val from = state.enabledWidgetIds.indexOf(session.draggedId)
    if (from < 0) return state
    val to = (from + delta).coerceIn(state.enabledWidgetIds.indices)
    if (from == to) return state
    val updated = state.enabledWidgetIds.toMutableList()
    updated.removeAt(from)
    updated.add(to, session.draggedId)
    return state.copy(enabledWidgetIds = updated, focusedId = session.originalFocus)
  }

  private fun drop(state: LauncherUiState): LauncherUiState {
    val session = state.widgetMove ?: return state
    if (state.overlayClosing || state.overlay !is LauncherOverlay.WidgetPanel) return state
    return state.copy(widgetMove = null, focusedId = session.originalFocus)
  }

  private fun cancel(state: LauncherUiState): LauncherUiState {
    val session = state.widgetMove ?: return state
    if (state.overlayClosing || state.overlay !is LauncherOverlay.WidgetPanel) return state
    return state.copy(
      enabledWidgetIds = session.originalOrder,
      widgetMove = null,
      focusedId = session.originalFocus,
    )
  }
}
