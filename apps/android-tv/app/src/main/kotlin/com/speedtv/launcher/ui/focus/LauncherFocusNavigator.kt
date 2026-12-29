package com.speedtv.launcher.ui.focus

import com.speedtv.launcher.data.HomeTab
import com.speedtv.launcher.data.LauncherCatalog
import com.speedtv.launcher.data.WidgetId
import com.speedtv.launcher.ui.LauncherAction
import com.speedtv.launcher.ui.LauncherOverlay
import com.speedtv.launcher.ui.LauncherUiState
import com.speedtv.launcher.ui.home.widgets.WidgetGridPlanner
import com.speedtv.launcher.ui.home.widgets.WidgetPlacement
import kotlin.math.abs

enum class LauncherDirection { LEFT, RIGHT, UP, DOWN }

private data class FocusRect(val id: FocusId, val column: Float, val row: Float, val columns: Float, val rows: Float) {
  val centerX get() = column + columns / 2f
  val centerY get() = row + rows / 2f
}

object LauncherFocusNavigator {
  val toolbarOrder: List<FocusId> = listOf(
    FocusId.TabHome, FocusId.TabWatching, FocusId.ToolbarSearch,
    FocusId.ToolbarWidgets, FocusId.ToolbarWallpaper, FocusId.ToolbarSettings,
  )
  val dockOrder: List<FocusId> = LauncherCatalog.dockApps.map { FocusId.DockApp(it.id) } + FocusId.DockLibrary

  fun toolbarTarget(current: FocusId, delta: Int): FocusId {
    val selectedFallback = if (current == FocusId.TabWatching) 1 else 0
    val index = toolbarOrder.indexOf(current).let { if (it < 0) selectedFallback else it }
    return toolbarOrder[(index + delta).coerceIn(toolbarOrder.indices)]
  }

  fun nextFocus(state: LauncherUiState, direction: LauncherDirection): FocusId? {
    if (state.overlayClosing) return null
    return when (val overlay = state.overlay) {
      LauncherOverlay.AppLibrary -> libraryNext(state.focusedId, direction)
      is LauncherOverlay.WallpaperPanel -> wallpaperNext(state.focusedId, direction, state.wallpaperId)
      is LauncherOverlay.WidgetPanel -> widgetPanelNext(state.focusedId, direction)
      LauncherOverlay.None -> homeNext(state, direction)
    }
  }

  private fun homeNext(state: LauncherUiState, direction: LauncherDirection): FocusId? {
    val current = state.focusedId
    if (current in toolbarOrder) {
      return when (direction) {
        LauncherDirection.LEFT -> toolbarTarget(current, -1)
        LauncherDirection.RIGHT -> toolbarTarget(current, 1)
        LauncherDirection.DOWN -> defaultContentFocus(state)
        LauncherDirection.UP -> null
      }
    }
    if (current.isDockFocus) {
      val index = dockOrder.indexOf(current).coerceAtLeast(0)
      return when (direction) {
        LauncherDirection.LEFT -> dockOrder[(index - 1).coerceAtLeast(0)]
        LauncherDirection.RIGHT -> dockOrder[(index + 1).coerceAtMost(dockOrder.lastIndex)]
        LauncherDirection.UP -> defaultContentFocus(state)
        LauncherDirection.DOWN -> null
      }
    }
    if (current is FocusId.Media) {
      val index = state.content.continueWatching.indexOfFirst { it.id == current.id }.coerceAtLeast(0)
      return when (direction) {
        LauncherDirection.LEFT -> FocusId.Media(state.content.continueWatching[(index - 1).coerceAtLeast(0)].id)
        LauncherDirection.RIGHT -> FocusId.Media(state.content.continueWatching[(index + 1).coerceAtMost(state.content.continueWatching.lastIndex)].id)
        LauncherDirection.UP -> FocusId.TabWatching
        LauncherDirection.DOWN -> dockOrder[index.coerceAtMost(6)]
      }
    }
    if (current is FocusId.Input) {
      val index = state.content.inputs.indexOfFirst { it.id == current.id }.coerceAtLeast(0)
      when (direction) {
        LauncherDirection.LEFT -> return FocusId.Input(state.content.inputs[(index - 1).coerceAtLeast(0)].id)
        LauncherDirection.RIGHT -> return FocusId.Input(state.content.inputs[(index + 1).coerceAtMost(state.content.inputs.lastIndex)].id)
        LauncherDirection.UP -> return FocusId.TabHome
        LauncherDirection.DOWN -> Unit
      }
    }
    if (current is FocusId.Input || current is FocusId.HomeWidget) {
      val placements = WidgetGridPlanner.plan(state.enabledWidgetIds).placements
      val spatial = spatialHomeTarget(current, direction, placements)
      if (spatial != null) return spatial
      if (direction == LauncherDirection.UP) return FocusId.TabHome
      if (direction == LauncherDirection.DOWN) {
        val column = when (current) {
          is FocusId.Input -> state.content.inputs.indexOfFirst { it.id == current.id }.coerceAtLeast(0).toFloat()
          is FocusId.HomeWidget -> placements.firstOrNull { it.id == current.id }?.let { it.column + it.columnSpan / 2f } ?: 0f
          else -> 0f
        }
        val dockIndex = if (current is FocusId.Input) column.toInt() else (column / 8f * 7f).toInt()
        return dockOrder[dockIndex.coerceIn(0, 6)]
      }
    }
    return null
  }

  private fun spatialHomeTarget(current: FocusId, direction: LauncherDirection, placements: List<WidgetPlacement>): FocusId? {
    if (direction == LauncherDirection.UP || direction == LauncherDirection.DOWN || current is FocusId.HomeWidget) {
      val source = when (current) {
        is FocusId.Input -> FocusRect(current, if (current.id == "hdmi2") 1f else 0f, -1f, 1f, 1f)
        is FocusId.HomeWidget -> placements.firstOrNull { it.id == current.id }?.let {
          FocusRect(current, it.column.toFloat(), it.row.toFloat(), it.columnSpan.toFloat(), it.rowSpan.toFloat())
        }
        else -> null
      } ?: return null
      val candidates = placements.map {
        FocusRect(FocusId.HomeWidget(it.id), it.column.toFloat(), it.row.toFloat(), it.columnSpan.toFloat(), it.rowSpan.toFloat())
      } + listOf(
        FocusRect(FocusId.Input("hdmi1"), 0f, -1f, 1f, 1f),
        FocusRect(FocusId.Input("hdmi2"), 1f, -1f, 1f, 1f),
      )
      return candidates.filter { it.id != current }.filter { candidate ->
        when (direction) {
          LauncherDirection.LEFT -> source.centerX - candidate.centerX >= .5f
          LauncherDirection.RIGHT -> candidate.centerX - source.centerX >= .5f
          LauncherDirection.UP -> source.centerY - candidate.centerY >= .5f
          LauncherDirection.DOWN -> candidate.centerY - source.centerY >= .5f
        }
      }.minByOrNull { candidate ->
        val primary = when (direction) {
          LauncherDirection.LEFT, LauncherDirection.RIGHT -> abs(source.centerX - candidate.centerX)
          LauncherDirection.UP, LauncherDirection.DOWN -> abs(source.centerY - candidate.centerY)
        }
        val cross = when (direction) {
          LauncherDirection.LEFT, LauncherDirection.RIGHT -> abs(source.centerY - candidate.centerY) * 3f
          LauncherDirection.UP, LauncherDirection.DOWN -> abs(source.centerX - candidate.centerX) * 1.35f
        }
        primary + cross
      }?.id
    }
    return null
  }

  private fun libraryNext(current: FocusId, direction: LauncherDirection): FocusId? {
    val apps = LauncherCatalog.libraryApps
    if (current == FocusId.LibraryClose) return if (direction == LauncherDirection.DOWN) FocusId.LibraryApp("netflix") else null
    val app = current as? FocusId.LibraryApp ?: return null
    val index = apps.indexOfFirst { it.id == app.id }
    if (index < 0) return FocusId.LibraryApp("netflix")
    val row = index / 7
    val column = index % 7
    val lastRow = apps.lastIndex / 7
    return when (direction) {
      LauncherDirection.LEFT -> if (column > 0) FocusId.LibraryApp(apps[index - 1].id) else current
      LauncherDirection.RIGHT -> if (column < 6 && index + 1 < apps.size && (index + 1) / 7 == row) FocusId.LibraryApp(apps[index + 1].id) else current
      LauncherDirection.UP -> if (row == 0) FocusId.LibraryClose else FocusId.LibraryApp(apps[index - 7].id)
      LauncherDirection.DOWN -> when {
        index + 7 < apps.size -> FocusId.LibraryApp(apps[index + 7].id)
        row < lastRow -> {
          val start = lastRow * 7
          val count = apps.size - start
          FocusId.LibraryApp(apps[start + column.coerceAtMost(count - 1)].id)
        }
        else -> null
      }
    }
  }

  private fun wallpaperNext(current: FocusId, direction: LauncherDirection, selected: com.speedtv.launcher.data.WallpaperId): FocusId? {
    if (direction == LauncherDirection.LEFT || direction == LauncherDirection.RIGHT) return null
    val choices = LauncherCatalog.wallpapers.map { FocusId.WallpaperChoice(it.id) }
    if (current == FocusId.PanelClose) return if (direction == LauncherDirection.DOWN) FocusId.WallpaperChoice(selected) else null
    val index = choices.indexOf(current)
    if (index < 0) return FocusId.WallpaperChoice(selected)
    return when (direction) {
      LauncherDirection.UP -> if (index == 0) FocusId.PanelClose else choices[index - 1]
      LauncherDirection.DOWN -> if (index == choices.lastIndex) null else choices[index + 1]
      else -> null
    }
  }

  private fun widgetPanelNext(current: FocusId, direction: LauncherDirection): FocusId? {
    if (direction == LauncherDirection.LEFT || direction == LauncherDirection.RIGHT) return null
    val choices = WidgetId.entries.map { FocusId.WidgetChoice(it) }
    if (current == FocusId.PanelClose) return if (direction == LauncherDirection.DOWN) choices.first() else null
    val index = choices.indexOf(current)
    if (index < 0) return choices.first()
    return when (direction) {
      LauncherDirection.UP -> if (index == 0) FocusId.PanelClose else choices[index - 1]
      LauncherDirection.DOWN -> if (index == choices.lastIndex) null else choices[index + 1]
      else -> null
    }
  }
}

fun defaultContentFocus(state: LauncherUiState): FocusId = when (state.selectedTab) {
  HomeTab.CONTINUE_WATCHING -> state.lastWatchingContentFocus as? FocusId.Media ?: FocusId.Media("dune")
  HomeTab.HOME -> when (val last = state.lastHomeContentFocus) {
    is FocusId.HomeWidget -> if (last.id in state.enabledWidgetIds) last else FocusId.Input("hdmi1")
    is FocusId.Input -> last
    else -> FocusId.Input("hdmi1")
  }
}

fun activationFor(id: FocusId): LauncherAction? = when (id) {
  FocusId.TabHome -> LauncherAction.SelectTab(HomeTab.HOME, true)
  FocusId.TabWatching -> LauncherAction.SelectTab(HomeTab.CONTINUE_WATCHING, true)
  FocusId.ToolbarSearch -> LauncherAction.SearchUnavailable
  FocusId.ToolbarWidgets -> LauncherAction.OpenWidgetPanel
  FocusId.ToolbarWallpaper -> LauncherAction.OpenWallpaperPanel
  FocusId.ToolbarSettings -> LauncherAction.SettingsUnavailable
  is FocusId.Input -> LauncherAction.ActivateInput(id.id)
  is FocusId.Media -> LauncherAction.ActivateMedia(id.id)
  is FocusId.HomeWidget -> LauncherAction.ActivateWidget(id.id)
  is FocusId.DockApp -> LauncherAction.ActivateApp(id.id)
  FocusId.DockLibrary -> LauncherAction.OpenAppLibrary
  is FocusId.LibraryApp -> LauncherAction.ActivateApp(id.id)
  FocusId.LibraryClose, FocusId.PanelClose -> LauncherAction.CloseOverlay
  is FocusId.WallpaperChoice -> LauncherAction.ChooseWallpaper(id.id)
  is FocusId.WidgetChoice -> LauncherAction.ToggleWidget(id.id)
}
