package com.speedtv.launcher.ui.focus

import com.speedtv.launcher.data.HomeTab
import com.speedtv.launcher.data.LauncherCatalog
import com.speedtv.launcher.data.WallpaperId
import com.speedtv.launcher.data.WidgetId
import com.speedtv.launcher.ui.LauncherOverlay
import com.speedtv.launcher.ui.LauncherUiState
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class LauncherFocusNavigatorTest {
  private fun state(
    focus: FocusId,
    overlay: LauncherOverlay = LauncherOverlay.None,
    tab: HomeTab = HomeTab.HOME,
    widgets: List<WidgetId> = emptyList(),
  ) = LauncherUiState(
    isReady = true,
    selectedTab = tab,
    focusedId = focus,
    overlay = overlay,
    enabledWidgetIds = widgets,
  )

  private fun next(
    focus: FocusId,
    direction: LauncherDirection,
    overlay: LauncherOverlay = LauncherOverlay.None,
    tab: HomeTab = HomeTab.HOME,
    widgets: List<WidgetId> = emptyList(),
  ) = LauncherFocusNavigator.nextFocus(state(focus, overlay, tab, widgets), direction)

  @Test
  fun `toolbar follows exact order and clamps without wrapping`() {
    val expected = listOf(
      FocusId.TabHome,
      FocusId.TabWatching,
      FocusId.TabGallery,
      FocusId.TabIptv,
      FocusId.TabGaming,
      FocusId.TabInsights,
      FocusId.ToolbarSearch,
      FocusId.ToolbarWidgets,
      FocusId.ToolbarWallpaper,
      FocusId.ToolbarWifi,
      FocusId.ToolbarSettings,
    )
    assertEquals(expected, LauncherFocusNavigator.toolbarOrder)
    expected.forEachIndexed { index, focus ->
      assertEquals(expected[(index - 1).coerceAtLeast(0)], next(focus, LauncherDirection.LEFT))
      assertEquals(expected[(index + 1).coerceAtMost(expected.lastIndex)], next(focus, LauncherDirection.RIGHT))
    }
    assertNull(next(FocusId.TabHome, LauncherDirection.UP))
  }

  @Test
  fun `dock navigation follows real installed component ids instead of mock ids`() {
    val realDock = LauncherCatalog.dockApps.mapIndexed { index, app ->
      app.copy(id = "com.vendor.tv$index/.MainActivity")
    }
    val content = LauncherCatalog.content.copy(dockApps = realDock)
    val base = LauncherUiState(isReady = true, content = content)
    val second = FocusId.DockApp(realDock[1].id)
    val last = FocusId.DockApp(realDock.last().id)

    assertEquals(
      FocusId.DockApp(realDock.first().id),
      LauncherFocusNavigator.nextFocus(base.copy(focusedId = second), LauncherDirection.LEFT),
    )
    assertEquals(
      FocusId.DockApp(realDock[2].id),
      LauncherFocusNavigator.nextFocus(base.copy(focusedId = second), LauncherDirection.RIGHT),
    )
    assertEquals(
      FocusId.DockLibrary,
      LauncherFocusNavigator.nextFocus(base.copy(focusedId = last), LauncherDirection.RIGHT),
    )
  }

  @Test
  fun `dock follows exact seven tile order and returns to content`() {
    val expected = LauncherCatalog.dockApps.map { FocusId.DockApp(it.id) } + FocusId.DockLibrary
    assertEquals(7, expected.size)
    assertEquals(expected, LauncherFocusNavigator.dockOrder)
    expected.forEachIndexed { index, focus ->
      assertEquals(expected[(index - 1).coerceAtLeast(0)], next(focus, LauncherDirection.LEFT))
      assertEquals(expected[(index + 1).coerceAtMost(expected.lastIndex)], next(focus, LauncherDirection.RIGHT))
      // Home has no inputs/widgets here, so Dock Up returns to the toolbar tab.
      assertEquals(FocusId.TabHome, next(focus, LauncherDirection.UP))
      assertNull(next(focus, LauncherDirection.DOWN))
    }
  }

  @Test
  fun `continue watching traverses four cards without wrapping`() {
    val media = LauncherCatalog.continueWatching.map { FocusId.Media(it.id) }
    media.forEachIndexed { index, focus ->
      assertEquals(media[(index - 1).coerceAtLeast(0)], next(focus, LauncherDirection.LEFT, tab = HomeTab.CONTINUE_WATCHING))
      assertEquals(media[(index + 1).coerceAtMost(3)], next(focus, LauncherDirection.RIGHT, tab = HomeTab.CONTINUE_WATCHING))
      assertEquals(FocusId.TabWatching, next(focus, LauncherDirection.UP, tab = HomeTab.CONTINUE_WATCHING))
    }
  }

  @Test
  fun `library uses six wide columns close button and nearest valid short row cell`() {
    fun app(index: Int) = FocusId.LibraryApp(LauncherCatalog.libraryApps[index].id)
    fun libraryNext(index: Int, direction: LauncherDirection) = next(app(index), direction, LauncherOverlay.AppLibrary)

    assertEquals(FocusId.LibraryClose, libraryNext(0, LauncherDirection.UP))
    assertEquals(app(0), next(FocusId.LibraryClose, LauncherDirection.DOWN, LauncherOverlay.AppLibrary))
    assertEquals(app(0), libraryNext(0, LauncherDirection.LEFT))
    assertEquals(app(1), libraryNext(0, LauncherDirection.RIGHT))
    assertEquals(app(5), libraryNext(5, LauncherDirection.RIGHT))
    assertEquals(app(7), libraryNext(6, LauncherDirection.RIGHT))
    assertEquals(app(0), libraryNext(6, LauncherDirection.UP))
    assertEquals(app(12), libraryNext(6, LauncherDirection.DOWN))
    assertEquals(app(18), libraryNext(12, LauncherDirection.DOWN))
    assertEquals(app(18), libraryNext(13, LauncherDirection.DOWN))
    assertNull(libraryNext(18, LauncherDirection.DOWN))
  }

  @Test
  fun `wallpaper focus follows selection and horizontal keys do not escape`() {
    val overlay = LauncherOverlay.WallpaperPanel(FocusId.ToolbarWallpaper)
    val spectrum = FocusId.WallpaperChoice(WallpaperId.SPECTRUM)
    val quintet = FocusId.WallpaperChoice(WallpaperId.QUINTET)
    val duo = FocusId.WallpaperChoice(WallpaperId.DUO)
    val blank = FocusId.WallpaperChoice(WallpaperId.GRAPHITE)
    assertEquals(FocusId.PanelClose, next(spectrum, LauncherDirection.UP, overlay))
    assertEquals(quintet, next(spectrum, LauncherDirection.DOWN, overlay))
    assertEquals(blank, next(duo, LauncherDirection.DOWN, overlay))
    assertNull(next(blank, LauncherDirection.DOWN, overlay))
    assertNull(next(duo, LauncherDirection.LEFT, overlay))
    assertEquals(
      duo,
      LauncherFocusNavigator.nextFocus(
        state(FocusId.PanelClose, overlay).copy(wallpaperId = WallpaperId.DUO),
        LauncherDirection.DOWN,
      ),
    )
  }

  @Test
  fun `widget panel traverses all twelve choices and traps focus`() {
    val overlay = LauncherOverlay.WidgetPanel(FocusId.ToolbarWidgets)
    val choices = WidgetId.entries.map { FocusId.WidgetChoice(it) }
    assertEquals(12, choices.size)
    assertEquals(FocusId.PanelClose, next(choices.first(), LauncherDirection.UP, overlay))
    choices.dropLast(1).forEachIndexed { index, focus ->
      assertEquals(choices[index + 1], next(focus, LauncherDirection.DOWN, overlay))
      assertNull(next(focus, LauncherDirection.LEFT, overlay))
      assertNull(next(focus, LauncherDirection.RIGHT, overlay))
    }
    assertNull(next(choices.last(), LauncherDirection.DOWN, overlay))
  }

  @Test
  fun `widget panel choices are enabled layout order followed by disabled catalog order`() {
    val enabled = listOf(WidgetId.PHOTO_GALLERY, WidgetId.WEATHER, WidgetId.MINI_CLOCK)
    val panelState = state(
      focus = FocusId.WidgetChoice(WidgetId.PHOTO_GALLERY),
      overlay = LauncherOverlay.WidgetPanel(FocusId.ToolbarWidgets),
      widgets = enabled,
    )
    val expected = enabled + WidgetId.entries.filterNot { it in enabled }

    assertEquals(expected, LauncherFocusNavigator.widgetPanelChoiceIds(panelState))
    assertEquals(expected.size, LauncherFocusNavigator.widgetPanelChoiceIds(panelState).distinct().size)
    assertEquals(
      FocusId.WidgetChoice(WidgetId.WEATHER),
      LauncherFocusNavigator.nextFocus(panelState, LauncherDirection.DOWN),
    )
    assertEquals(
      FocusId.PanelClose,
      LauncherFocusNavigator.nextFocus(panelState, LauncherDirection.UP),
    )
    assertEquals(
      FocusId.WidgetChoice(WidgetId.PHOTO_GALLERY),
      LauncherFocusNavigator.nextFocus(
        panelState.copy(focusedId = FocusId.PanelClose),
        LauncherDirection.DOWN,
      ),
    )
  }

  @Test
  fun `ordinary panel navigation is disabled throughout a move session`() {
    val enabled = listOf(WidgetId.WEATHER, WidgetId.PHOTO_GALLERY, WidgetId.MINI_CLOCK)
    val focus = FocusId.WidgetChoice(WidgetId.PHOTO_GALLERY)
    val moving = state(
      focus = focus,
      overlay = LauncherOverlay.WidgetPanel(FocusId.ToolbarWidgets),
      widgets = enabled,
    ).copy(
      widgetMove = com.speedtv.launcher.ui.WidgetMoveSession(
        draggedId = WidgetId.PHOTO_GALLERY,
        originalOrder = enabled,
        originalFocus = focus,
        pickupGeneration = 1L,
      ),
    )

    LauncherDirection.entries.forEach { direction ->
      assertNull(LauncherFocusNavigator.nextFocus(moving, direction))
    }
  }

  @Test
  fun `hidden removed widget never remains the default content target`() {
    val stale = LauncherUiState(
      isReady = true,
      enabledWidgetIds = emptyList(),
      lastHomeContentFocus = FocusId.HomeWidget(WidgetId.WEATHER),
    )
    assertEquals(FocusId.TabHome, defaultContentFocus(stale))
    val visible = stale.copy(enabledWidgetIds = listOf(WidgetId.WEATHER))
    assertEquals(FocusId.HomeWidget(WidgetId.WEATHER), defaultContentFocus(visible))
  }

  @Test
  fun `continue watching rows run watch next inputs recommended and keep all items`() {
    val watch = (1..6).map { LauncherCatalog.continueWatching.first().copy(id = "watch-$it") }
    val recs = (1..6).map {
      LauncherCatalog.continueWatching.first().copy(id = "rec-$it", kind = com.speedtv.launcher.data.MediaKind.RECOMMENDATION)
    }
    val inputs = LauncherCatalog.content.inputs.take(2)
    val content = LauncherCatalog.content.copy(continueWatching = watch, recommendations = recs, inputs = inputs)
    val tab = LauncherUiState(isReady = true, content = content, selectedTab = HomeTab.CONTINUE_WATCHING)

    // Past the fourth card still navigates (rows are no longer capped at four).
    assertEquals(FocusId.Media("watch-6"), LauncherFocusNavigator.nextFocus(tab.copy(focusedId = FocusId.Media("watch-5")), LauncherDirection.RIGHT))
    assertEquals(FocusId.Media("rec-6"), LauncherFocusNavigator.nextFocus(tab.copy(focusedId = FocusId.Media("rec-5")), LauncherDirection.RIGHT))

    // Vertical order: watch next -> Recommended -> Inputs -> Dock.
    assertEquals(FocusId.Media("rec-1"), LauncherFocusNavigator.nextFocus(tab.copy(focusedId = FocusId.Media("watch-1")), LauncherDirection.DOWN))
    assertEquals(FocusId.Input(inputs[0].id), LauncherFocusNavigator.nextFocus(tab.copy(focusedId = FocusId.Media("rec-1")), LauncherDirection.DOWN))
    assertEquals(FocusId.Media("watch-1"), LauncherFocusNavigator.nextFocus(tab.copy(focusedId = FocusId.Media("rec-1")), LauncherDirection.UP))
    assertEquals(FocusId.Media("rec-1"), LauncherFocusNavigator.nextFocus(tab.copy(focusedId = FocusId.Input(inputs[0].id)), LauncherDirection.UP))
    assertEquals(FocusId.DockApp(LauncherCatalog.dockApps.first().id), LauncherFocusNavigator.nextFocus(tab.copy(focusedId = FocusId.Input(inputs[0].id)), LauncherDirection.DOWN))
    assertEquals(FocusId.Input(inputs[1].id), LauncherFocusNavigator.nextFocus(tab.copy(focusedId = FocusId.Input(inputs[0].id)), LauncherDirection.RIGHT))

    // A remembered input is restored on the Continue Watching tab, not on Home.
    val remembered = tab.copy(lastWatchingContentFocus = FocusId.Input(inputs[1].id))
    assertEquals(FocusId.Input(inputs[1].id), defaultContentFocus(remembered))
    assertEquals(FocusId.TabHome, defaultContentFocus(remembered.copy(selectedTab = HomeTab.HOME)))
  }

  @Test
  fun `closing overlays reject all navigation`() {
    val closing = LauncherUiState(
      isReady = true,
      focusedId = FocusId.LibraryApp("netflix"),
      overlay = LauncherOverlay.AppLibrary,
      overlayClosing = true,
    )
    LauncherDirection.entries.forEach { direction ->
      assertNull(LauncherFocusNavigator.nextFocus(closing, direction))
    }
  }
}
