package com.speedtv.launcher.ui

import androidx.compose.ui.input.key.Key
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertIsNotSelected
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.unit.height
import androidx.compose.ui.unit.width
import com.speedtv.launcher.data.LauncherPreferences
import com.speedtv.launcher.data.WidgetId
import com.speedtv.launcher.ui.focus.FocusId
import com.speedtv.launcher.ui.focus.SettingsSection
import com.speedtv.launcher.ui.focus.testTag
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test

@OptIn(ExperimentalTestApi::class)
class WidgetPanelTest {
  @get:Rule val composeTestRule = createComposeRule()

  private fun SemanticsNodeInteraction.remoteKey(key: Key) {
    performKeyInput {
      keyDown(key)
      keyUp(key)
    }
    composeTestRule.waitForIdle()
  }

  private fun choiceTag(id: WidgetId) = FocusId.WidgetChoice(id).testTag()

  private fun bounds(tag: String) = composeTestRule.onNodeWithTag(tag).getUnclippedBoundsInRoot()

  private fun openWidgetPanel() {
    // From a Home widget this moves up to the toolbar; from the toolbar tab it stays put.
    composeTestRule.onNodeWithTag("tab_home").remoteKey(Key.DirectionUp)
    composeTestRule.onNodeWithTag("tab_home").remoteKey(Key.DirectionRight)
    composeTestRule.onNodeWithTag("tab_watching").remoteKey(Key.DirectionRight)
    composeTestRule.onNodeWithTag("toolbar_search").remoteKey(Key.DirectionRight)
    composeTestRule.onNodeWithTag("toolbar_widgets").assertIsFocused().remoteKey(Key.DirectionCenter)
    composeTestRule.waitForTag("settings_panel")
  }

  private fun showHomeFromWidgetToolbar() {
    composeTestRule.onNodeWithTag("toolbar_widgets").remoteKey(Key.DirectionLeft)
    composeTestRule.onNodeWithTag("toolbar_search").remoteKey(Key.DirectionLeft)
    composeTestRule.onNodeWithTag("tab_watching").remoteKey(Key.DirectionLeft)
    composeTestRule.onNodeWithTag("tab_home").assertIsFocused().remoteKey(Key.DirectionCenter)
    composeTestRule.waitForIdle()
  }

  @Test
  fun weather_add_remove_is_immediate_persisted_and_back_restores_toolbar_focus() {
    val (viewModel, store) = composeTestRule.launchLauncher()
    openWidgetPanel()
    assertEquals(
      LauncherOverlay.SettingsPanel(SettingsSection.WIDGETS, FocusId.ToolbarWidgets),
      viewModel.uiState.value.overlay,
    )
    composeTestRule.onNodeWithTag(choiceTag(WidgetId.WEATHER)).assertIsFocused().assertIsNotSelected()
    composeTestRule.onNodeWithTag("input_hdmi1").assertDoesNotExist()
    WidgetId.entries.forEach { id -> composeTestRule.onNodeWithTag(choiceTag(id)).assertExists() }

    composeTestRule.onNodeWithTag(choiceTag(WidgetId.WEATHER)).remoteKey(Key.DirectionCenter)
    composeTestRule.onNodeWithTag(choiceTag(WidgetId.WEATHER)).assertIsSelected()
    composeTestRule.onNodeWithTag("settings_panel").assertExists()
    assertEquals(listOf(WidgetId.WEATHER), viewModel.uiState.value.enabledWidgetIds)
    composeTestRule.waitForIdle()
    assertEquals(listOf(WidgetId.WEATHER), store.widgetWrites.last())

    composeTestRule.onNodeWithTag(choiceTag(WidgetId.WEATHER)).remoteKey(Key.Back)
    composeTestRule.waitForTagToDisappear("settings_panel")
    composeTestRule.onNodeWithTag("toolbar_widgets").assertIsFocused()
    showHomeFromWidgetToolbar()
    composeTestRule.onNodeWithTag("widget_weather").assertExists()

    openWidgetPanel()
    composeTestRule.onNodeWithTag(choiceTag(WidgetId.WEATHER)).remoteKey(Key.DirectionCenter)
    composeTestRule.onNodeWithTag(choiceTag(WidgetId.WEATHER)).assertIsNotSelected()
    assertEquals(emptyList<WidgetId>(), viewModel.uiState.value.enabledWidgetIds)
    composeTestRule.onNodeWithTag(choiceTag(WidgetId.WEATHER)).remoteKey(Key.Back)
    composeTestRule.waitForTagToDisappear("settings_panel")
    showHomeFromWidgetToolbar()
    composeTestRule.onNodeWithTag("widget_weather").assertDoesNotExist()
    composeTestRule.onNodeWithTag("widgets_section").assertDoesNotExist()
  }

  @Test
  fun all_12_widgets_retain_add_order_and_actual_standard_mini_gallery_bounds() {
    val (viewModel, _) = composeTestRule.launchLauncher()
    openWidgetPanel()
    WidgetId.entries.forEachIndexed { index, id ->
      composeTestRule.onNodeWithTag(choiceTag(id)).assertIsFocused().remoteKey(Key.DirectionCenter)
      composeTestRule.onNodeWithTag(choiceTag(id)).assertIsSelected()
      if (index < WidgetId.entries.lastIndex) {
        composeTestRule.onNodeWithTag(choiceTag(id)).remoteKey(Key.DirectionDown)
      }
    }
    assertEquals(WidgetId.entries.toList(), viewModel.uiState.value.enabledWidgetIds)

    composeTestRule.onNodeWithTag(choiceTag(WidgetId.PHOTO_GALLERY)).remoteKey(Key.Back)
    composeTestRule.waitForTagToDisappear("settings_panel")
    showHomeFromWidgetToolbar()
    composeTestRule.waitForTag("widget_board")
    WidgetId.entries.forEach { id -> composeTestRule.onNodeWithTag(FocusId.HomeWidget(id).testTag()).assertExists() }

    val rootHeight = bounds("tv_root").height.value
    // Composition uses the 1.35x TV design scale: 1080 design units -> 800dp.
    val scale = rootHeight / (1080f / 1.35f)
    val board = bounds("widget_board")
    val weather = bounds("widget_weather")
    val mini = bounds("widget_mini_weather")
    val gallery = bounds("widget_gallery")
    val gapX = 18f * scale
    val unit = (board.width.value - 7f * gapX) / 8f

    assertEquals(188f * scale, weather.height.value, .5f)
    assertEquals(2f * unit + gapX, weather.width.value, .5f)
    assertEquals(unit, mini.width.value, .5f)
    assertEquals(188f * scale, mini.height.value, .5f)
    assertEquals(4f * unit + 3f * gapX, gallery.width.value, .5f)
    assertEquals(396f * scale, gallery.height.value, .5f)

    val cards = WidgetId.entries.map { id -> id to bounds(FocusId.HomeWidget(id).testTag()) }
    cards.forEachIndexed { index, (id, a) ->
      cards.drop(index + 1).forEach { (otherId, b) ->
        val overlaps = a.left < b.right && a.right > b.left && a.top < b.bottom && a.bottom > b.top
        assertFalse("$id overlaps $otherId", overlaps)
      }
    }
  }

  @Test
  fun dense_mini_backfill_is_reflected_in_actual_layout_coordinates() {
    val ids = listOf(
      WidgetId.PHOTO_GALLERY,
      WidgetId.WEATHER,
      WidgetId.MINI_WEATHER,
      WidgetId.MINI_CLOCK,
      WidgetId.MINI_DATE,
    )
    composeTestRule.launchLauncher(LauncherPreferences(enabledWidgetIds = ids))
    composeTestRule.waitForTag("widget_board")
    val scale = bounds("tv_root").height.value / (1080f / 1.35f)
    val board = bounds("widget_board")
    val gallery = bounds("widget_gallery")
    val miniDate = bounds("widget_mini_date")
    assertEquals(board.top.value, gallery.top.value, .5f)
    assertEquals(board.top.value + 208f * scale, miniDate.top.value, .5f)
    assertTrue(miniDate.top.value < gallery.bottom.value)
  }

  @Test
  fun two_widgets_fit_fully_above_a_bottom_pinned_dock_without_a_dead_band() {
    composeTestRule.launchLauncher(
      LauncherPreferences(enabledWidgetIds = listOf(WidgetId.WEATHER, WidgetId.SECONDS_CLOCK)),
    )
    composeTestRule.waitForTag("widget_board")
    val scale = bounds("tv_root").height.value / (1080f / 1.35f)
    val root = bounds("tv_root")
    val viewport = bounds("home_content")
    val dock = bounds("dock")
    val weather = bounds("widget_weather")
    val clock = bounds("widget_clock")

    // Widget cards are fully inside the scroll viewport, not cut off at rest.
    assertTrue("weather clipped", weather.bottom.value <= viewport.bottom.value + .5f)
    assertTrue("clock clipped", clock.bottom.value <= viewport.bottom.value + .5f)

    // Dock is flush with the bottom edge and does not overlap the viewport.
    assertEquals(root.bottom.value, dock.bottom.value, .5f)
    assertTrue("dock overlaps content", dock.top.value >= viewport.bottom.value - .5f)
    // Only the intended 16dp main-to-dock gap remains; no reserved empty band.
    assertEquals(16f * scale, (dock.top - viewport.bottom).value, 1.5f)
  }

  @Test
  fun panel_traps_remote_focus_and_weather_up_reaches_close() {
    composeTestRule.launchLauncher()
    openWidgetPanel()
    composeTestRule.onNodeWithTag(choiceTag(WidgetId.WEATHER)).remoteKey(Key.DirectionRight)
    composeTestRule.onNodeWithTag(choiceTag(WidgetId.WEATHER)).assertIsFocused()
    // Up from the first widget reaches its section tab, then the panel close button.
    composeTestRule.onNodeWithTag(choiceTag(WidgetId.WEATHER)).remoteKey(Key.DirectionUp)
    composeTestRule.onNodeWithTag("settings_tab_widgets").assertIsFocused().assertIsSelected()
    composeTestRule.onNodeWithTag("settings_tab_widgets").remoteKey(Key.DirectionUp)
    composeTestRule.onNodeWithTag("panel_close").assertIsFocused()
    composeTestRule.onNodeWithTag("panel_close").remoteKey(Key.DirectionDown)
    composeTestRule.onNodeWithTag("settings_tab_widgets").assertIsFocused()
    composeTestRule.onNodeWithTag("settings_tab_widgets").remoteKey(Key.DirectionDown)
    composeTestRule.onNodeWithTag(choiceTag(WidgetId.WEATHER)).assertIsFocused()
  }
}
