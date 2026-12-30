package com.speedtv.launcher.ui.focus

import com.speedtv.launcher.data.HomeTab
import com.speedtv.launcher.data.LauncherCatalog
import com.speedtv.launcher.data.WidgetId
import com.speedtv.launcher.ui.LauncherAction
import com.speedtv.launcher.ui.LauncherOverlay
import com.speedtv.launcher.ui.LauncherUiState
import com.speedtv.launcher.ui.SystemSettingsTarget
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
    FocusId.TabHome, FocusId.TabWatching, FocusId.TabGallery, FocusId.TabIptv,
    FocusId.TabGaming, FocusId.TabInsights, FocusId.ToolbarSearch,
    FocusId.ToolbarWidgets, FocusId.ToolbarWallpaper, FocusId.ToolbarWifi, FocusId.ToolbarSettings,
  )
  val fullScreenTabs: List<HomeTab> = listOf(HomeTab.GALLERY, HomeTab.IPTV, HomeTab.GAMING, HomeTab.INSIGHTS)
  val dockOrder: List<FocusId> = LauncherCatalog.dockApps.map { FocusId.DockApp(it.id) } + FocusId.DockLibrary

  fun toolbarTarget(current: FocusId, delta: Int): FocusId {
    val selectedFallback = if (current == FocusId.TabWatching) 1 else 0
    val index = toolbarOrder.indexOf(current).let { if (it < 0) selectedFallback else it }
    return toolbarOrder[(index + delta).coerceIn(toolbarOrder.indices)]
  }

  fun nextFocus(state: LauncherUiState, direction: LauncherDirection): FocusId? {
    if (state.overlayClosing) return null
    return when (val overlay = state.overlay) {
      LauncherOverlay.AppLibrary -> libraryNext(state.focusedId, direction, state.content.libraryApps.map { it.id })
      is LauncherOverlay.WallpaperPanel -> wallpaperNext(state.focusedId, direction, state.wallpaperId)
      is LauncherOverlay.WidgetPanel -> if (state.widgetMove == null) {
        widgetPanelNext(state.focusedId, direction, widgetPanelChoiceIds(state))
      } else null
      is LauncherOverlay.SettingsPanel -> if (state.widgetMove == null) {
        settingsNext(
          current = state.focusedId,
          direction = direction,
          section = overlay.section,
          content = settingsContentFocus(state, overlay.section),
        )
      } else null
      LauncherOverlay.None -> homeNext(state, direction)
    }
  }

  private fun homeNext(state: LauncherUiState, direction: LauncherDirection): FocusId? {
    val current = state.focusedId
    // Dock tiles come from the active catalog (real installed apps or mocks).
    // Never navigate against the static mock IDs once a real app catalog loads.
    val dockOrder = state.content.dockApps.map { FocusId.DockApp(it.id) } + FocusId.DockLibrary
    if (current in toolbarOrder) {
      return when (direction) {
        LauncherDirection.LEFT -> toolbarTarget(current, -1)
        LauncherDirection.RIGHT -> toolbarTarget(current, 1)
        LauncherDirection.DOWN -> {
          // With no widgets on Home (or empty Continue Watching), Down from the
          // toolbar goes straight to the first Dock tile.
          val target = defaultContentFocus(state)
          if (target in toolbarOrder) dockOrder.firstOrNull() ?: FocusId.DockLibrary else target
        }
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
      // Continue Watching tab rows, top to bottom: watch next, Inputs, Recommended.
      val watchNext = state.content.continueWatching
      val recommended = state.content.recommendations
      val inputs = state.content.inputs
      val watchIndex = watchNext.indexOfFirst { it.id == current.id }
      val recommendedIndex = recommended.indexOfFirst { it.id == current.id }
      if (watchIndex >= 0) {
        return when (direction) {
          LauncherDirection.LEFT -> FocusId.Media(watchNext[(watchIndex - 1).coerceAtLeast(0)].id)
          LauncherDirection.RIGHT -> FocusId.Media(watchNext[(watchIndex + 1).coerceAtMost(watchNext.lastIndex)].id)
          LauncherDirection.UP -> FocusId.TabWatching
          LauncherDirection.DOWN -> when {
            recommended.isNotEmpty() -> FocusId.Media(recommended[watchIndex.coerceAtMost(recommended.lastIndex)].id)
            inputs.isNotEmpty() -> FocusId.Input(inputs[watchIndex.coerceAtMost(inputs.lastIndex)].id)
            else -> dockOrder[watchIndex.coerceAtMost(6)]
          }
        }
      }
      if (recommendedIndex >= 0) {
        return when (direction) {
          LauncherDirection.LEFT -> FocusId.Media(recommended[(recommendedIndex - 1).coerceAtLeast(0)].id)
          LauncherDirection.RIGHT -> FocusId.Media(recommended[(recommendedIndex + 1).coerceAtMost(recommended.lastIndex)].id)
          LauncherDirection.UP -> watchNext.getOrNull(recommendedIndex)?.let { FocusId.Media(it.id) }
            ?: watchNext.lastOrNull()?.let { FocusId.Media(it.id) }
            ?: FocusId.TabWatching
          LauncherDirection.DOWN -> if (inputs.isNotEmpty()) {
            FocusId.Input(inputs[recommendedIndex.coerceAtMost(inputs.lastIndex)].id)
          } else {
            dockOrder[recommendedIndex.coerceAtMost(6)]
          }
        }
      }
      return watchNext.firstOrNull()?.let { FocusId.Media(it.id) }
        ?: inputs.firstOrNull()?.let { FocusId.Input(it.id) }
        ?: recommended.firstOrNull()?.let { FocusId.Media(it.id) }
        ?: FocusId.TabWatching
    }
    if (current is FocusId.Input) {
      val inputs = state.content.inputs
      if (inputs.isEmpty()) return if (direction == LauncherDirection.UP) FocusId.TabWatching else null
      val index = inputs.indexOfFirst { it.id == current.id }
      if (index < 0) return FocusId.Input(inputs.first().id)
      val watchNext = state.content.continueWatching
      val recommended = state.content.recommendations
      return when (direction) {
        LauncherDirection.LEFT -> FocusId.Input(inputs[(index - 1).coerceAtLeast(0)].id)
        LauncherDirection.RIGHT -> FocusId.Input(inputs[(index + 1).coerceAtMost(inputs.lastIndex)].id)
        LauncherDirection.UP -> recommended.getOrNull(index)?.let { FocusId.Media(it.id) }
          ?: recommended.lastOrNull()?.let { FocusId.Media(it.id) }
          ?: watchNext.getOrNull(index)?.let { FocusId.Media(it.id) }
          ?: watchNext.lastOrNull()?.let { FocusId.Media(it.id) }
          ?: FocusId.TabWatching
        LauncherDirection.DOWN -> dockOrder[index.coerceAtMost(6)]
      }
    }
    if (current is FocusId.HomeWidget) {
      val placements = WidgetGridPlanner.plan(state.enabledWidgetIds).placements
      val spatial = spatialHomeTarget(current, direction, placements, emptyList())
      if (spatial != null) return spatial
      if (direction == LauncherDirection.UP) return FocusId.TabHome
      if (direction == LauncherDirection.DOWN) {
        val column = placements.firstOrNull { it.id == current.id }?.let { it.column + it.columnSpan / 2f } ?: 0f
        val dockIndex = (column / 8f * 7f).toInt()
        return dockOrder[dockIndex.coerceIn(0, 6)]
      }
    }
    return null
  }

  private fun spatialHomeTarget(
    current: FocusId,
    direction: LauncherDirection,
    placements: List<WidgetPlacement>,
    inputIds: List<String>,
  ): FocusId? {
    if (direction == LauncherDirection.UP || direction == LauncherDirection.DOWN || current is FocusId.HomeWidget) {
      val source = when (current) {
        is FocusId.Input -> FocusRect(current, inputIds.indexOf(current.id).coerceAtLeast(0).toFloat(), -1f, 1f, 1f)
        is FocusId.HomeWidget -> placements.firstOrNull { it.id == current.id }?.let {
          FocusRect(current, it.column.toFloat(), it.row.toFloat(), it.columnSpan.toFloat(), it.rowSpan.toFloat())
        }
        else -> null
      } ?: return null
      val candidates = placements.map {
        FocusRect(FocusId.HomeWidget(it.id), it.column.toFloat(), it.row.toFloat(), it.columnSpan.toFloat(), it.rowSpan.toFloat())
      } + inputIds.mapIndexed { index, id ->
        FocusRect(FocusId.Input(id), index.toFloat(), -1f, 1f, 1f)
      }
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

  private fun libraryNext(current: FocusId, direction: LauncherDirection, apps: List<String>): FocusId? {
    if (current == FocusId.LibraryClose) {
      return if (direction == LauncherDirection.DOWN) apps.firstOrNull()?.let { FocusId.LibraryApp(it) } else null
    }
    val app = current as? FocusId.LibraryApp ?: return null
    if (apps.isEmpty()) return FocusId.LibraryClose
    val index = apps.indexOf(app.id)
    if (index < 0) return FocusId.LibraryApp(apps.first())
    val row = index / 6
    val column = index % 6
    val lastRow = apps.lastIndex / 6
    return when (direction) {
      LauncherDirection.LEFT -> if (column > 0) FocusId.LibraryApp(apps[index - 1]) else current
      LauncherDirection.RIGHT -> if (column < 5 && index + 1 < apps.size && (index + 1) / 6 == row) FocusId.LibraryApp(apps[index + 1]) else current
      LauncherDirection.UP -> if (row == 0) FocusId.LibraryClose else FocusId.LibraryApp(apps[index - 6])
      LauncherDirection.DOWN -> when {
        index + 6 < apps.size -> FocusId.LibraryApp(apps[index + 6])
        row < lastRow -> {
          val start = lastRow * 6
          val count = apps.size - start
          FocusId.LibraryApp(apps[start + column.coerceAtMost(count - 1)])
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

  fun widgetPanelChoiceIds(state: LauncherUiState): List<WidgetId> =
    state.enabledWidgetIds + LauncherCatalog.widgets.map { it.id }.filterNot { it in state.enabledWidgetIds }

  fun settingsContentFocus(state: LauncherUiState, section: SettingsSection): List<FocusId> = when (section) {
    SettingsSection.WALLPAPER -> LauncherCatalog.wallpapers.map { FocusId.WallpaperChoice(it.id) }
    SettingsSection.WIDGETS -> widgetPanelChoiceIds(state).map { FocusId.WidgetChoice(it) }
    SettingsSection.HEALTH -> SettingsActionId.entries.map { FocusId.SettingsAction(it) }
    SettingsSection.INTEGRATIONS -> SettingsIntegrationId.entries.map { FocusId.SettingsIntegration(it) }
  }

  fun initialSettingsFocus(state: LauncherUiState, section: SettingsSection): FocusId = when (section) {
    SettingsSection.WALLPAPER -> FocusId.WallpaperChoice(state.wallpaperId)
    SettingsSection.WIDGETS -> {
      val id = state.enabledWidgetIds.firstOrNull()
        ?: state.content.widgets.firstOrNull()?.id
        ?: WidgetId.WEATHER
      FocusId.WidgetChoice(id)
    }
    SettingsSection.HEALTH -> FocusId.SettingsAction(SettingsActionId.SYSTEM)
    SettingsSection.INTEGRATIONS -> FocusId.SettingsIntegration(SettingsIntegrationId.TMDB)
  }

  private fun settingsNext(
    current: FocusId,
    direction: LauncherDirection,
    section: SettingsSection,
    content: List<FocusId>,
  ): FocusId? {
    val tabs = SettingsSection.entries.map { FocusId.SettingsTab(it) }
    return when (direction) {
      LauncherDirection.LEFT, LauncherDirection.RIGHT -> {
        if (current !is FocusId.SettingsTab) return null
        val index = tabs.indexOf(current).coerceAtLeast(0)
        val delta = if (direction == LauncherDirection.LEFT) -1 else 1
        tabs[(index + delta).coerceIn(tabs.indices)]
      }
      LauncherDirection.UP -> when {
        current == FocusId.PanelClose -> null
        current is FocusId.SettingsTab -> FocusId.PanelClose
        content.isEmpty() -> FocusId.SettingsTab(section)
        else -> {
          val index = content.indexOf(current)
          if (index <= 0) FocusId.SettingsTab(section) else content[index - 1]
        }
      }
      LauncherDirection.DOWN -> when {
        current == FocusId.PanelClose -> FocusId.SettingsTab(section)
        current is FocusId.SettingsTab -> content.firstOrNull()
        else -> {
          val index = content.indexOf(current)
          if (index < 0) content.firstOrNull() else content.getOrNull(index + 1)
        }
      }
    }
  }

  private fun widgetPanelNext(
    current: FocusId,
    direction: LauncherDirection,
    ids: List<WidgetId>,
  ): FocusId? {
    if (direction == LauncherDirection.LEFT || direction == LauncherDirection.RIGHT) return null
    val choices = ids.map { FocusId.WidgetChoice(it) }
    if (current == FocusId.PanelClose) {
      return if (direction == LauncherDirection.DOWN) choices.firstOrNull() else null
    }
    val index = choices.indexOf(current)
    if (index < 0) return choices.firstOrNull()
    return when (direction) {
      LauncherDirection.UP -> if (index == 0) FocusId.PanelClose else choices[index - 1]
      LauncherDirection.DOWN -> if (index == choices.lastIndex) null else choices[index + 1]
      else -> null
    }
  }
}

fun defaultContentFocus(state: LauncherUiState): FocusId = when (state.selectedTab) {
  HomeTab.CONTINUE_WATCHING -> {
    val watchNext = state.content.continueWatching
    val recommended = state.content.recommendations
    val inputs = state.content.inputs
    when (val remembered = state.lastWatchingContentFocus) {
      is FocusId.Media -> if ((watchNext + recommended).any { it.id == remembered.id }) {
        remembered
      } else {
        firstWatchingContentFocus(state)
      }
      is FocusId.Input -> if (inputs.any { it.id == remembered.id }) remembered else firstWatchingContentFocus(state)
      else -> firstWatchingContentFocus(state)
    }
  }
  HomeTab.HOME -> when (val last = state.lastHomeContentFocus) {
    is FocusId.HomeWidget -> if (last.id in state.enabledWidgetIds) last else firstHomeContentFocus(state)
    else -> firstHomeContentFocus(state)
  }
  HomeTab.GALLERY -> FocusId.TabGallery
  HomeTab.IPTV -> FocusId.TabIptv
  HomeTab.GAMING -> FocusId.TabGaming
  HomeTab.INSIGHTS -> FocusId.TabInsights
}

fun FocusId.toHomeTabOrNull(): HomeTab? = when (this) {
  FocusId.TabHome -> HomeTab.HOME
  FocusId.TabWatching -> HomeTab.CONTINUE_WATCHING
  FocusId.TabGallery -> HomeTab.GALLERY
  FocusId.TabIptv -> HomeTab.IPTV
  FocusId.TabGaming -> HomeTab.GAMING
  FocusId.TabInsights -> HomeTab.INSIGHTS
  else -> null
}

fun HomeTab.tabFocusId(): FocusId = when (this) {
  HomeTab.HOME -> FocusId.TabHome
  HomeTab.CONTINUE_WATCHING -> FocusId.TabWatching
  HomeTab.GALLERY -> FocusId.TabGallery
  HomeTab.IPTV -> FocusId.TabIptv
  HomeTab.GAMING -> FocusId.TabGaming
  HomeTab.INSIGHTS -> FocusId.TabInsights
}

private fun firstWatchingContentFocus(state: LauncherUiState): FocusId =
  state.content.continueWatching.firstOrNull()?.let { FocusId.Media(it.id) }
    ?: state.content.inputs.firstOrNull()?.let { FocusId.Input(it.id) }
    ?: state.content.recommendations.firstOrNull()?.let { FocusId.Media(it.id) }
    ?: FocusId.TabWatching

private fun firstHomeContentFocus(state: LauncherUiState): FocusId =
  state.enabledWidgetIds.firstOrNull()?.let { FocusId.HomeWidget(it) }
    ?: FocusId.TabHome

fun activationFor(id: FocusId): LauncherAction? = when (id) {
  FocusId.TabHome -> LauncherAction.SelectTab(HomeTab.HOME, true)
  FocusId.TabWatching -> LauncherAction.SelectTab(HomeTab.CONTINUE_WATCHING, true)
  FocusId.TabGallery -> LauncherAction.SelectTab(HomeTab.GALLERY, true)
  FocusId.TabIptv -> LauncherAction.SelectTab(HomeTab.IPTV, true)
  FocusId.TabGaming -> LauncherAction.SelectTab(HomeTab.GAMING, true)
  FocusId.TabInsights -> LauncherAction.SelectTab(HomeTab.INSIGHTS, true)
  FocusId.ToolbarSearch -> LauncherAction.OpenSearch
  FocusId.ToolbarWidgets -> LauncherAction.OpenSettingsPanel(SettingsSection.WIDGETS, FocusId.ToolbarWidgets)
  FocusId.ToolbarWallpaper -> LauncherAction.OpenSettingsPanel(SettingsSection.WALLPAPER, FocusId.ToolbarWallpaper)
  FocusId.ToolbarWifi -> LauncherAction.OpenSystemSettings(SystemSettingsTarget.NETWORK)
  FocusId.ToolbarSettings -> LauncherAction.OpenSettingsPanel(SettingsSection.HEALTH, FocusId.ToolbarSettings)
  is FocusId.Input -> LauncherAction.ActivateInput(id.id)
  is FocusId.Media -> LauncherAction.ActivateMedia(id.id)
  is FocusId.HomeWidget -> LauncherAction.ActivateWidget(id.id)
  is FocusId.DockApp -> LauncherAction.ActivateApp(id.id)
  FocusId.DockLibrary -> LauncherAction.OpenAppLibrary
  is FocusId.LibraryApp -> LauncherAction.ActivateApp(id.id)
  FocusId.LibraryClose, FocusId.PanelClose -> LauncherAction.CloseOverlay
  is FocusId.WallpaperChoice -> LauncherAction.ChooseWallpaper(id.id)
  is FocusId.WidgetChoice -> LauncherAction.ToggleWidget(id.id)
  is FocusId.SettingsTab -> LauncherAction.SelectSettingsSection(id.section)
  is FocusId.SettingsAction -> LauncherAction.OpenSystemSettings(id.id.toTarget())
  is FocusId.SettingsIntegration -> LauncherAction.OpenIntegration(id.id)
}

private fun SettingsActionId.toTarget(): SystemSettingsTarget = when (this) {
  SettingsActionId.SYSTEM -> SystemSettingsTarget.SYSTEM
  SettingsActionId.NETWORK -> SystemSettingsTarget.NETWORK
  SettingsActionId.ACCESSIBILITY -> SystemSettingsTarget.ACCESSIBILITY
  SettingsActionId.USAGE_ACCESS -> SystemSettingsTarget.USAGE_ACCESS
}
