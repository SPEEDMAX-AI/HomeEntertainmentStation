package com.speedtv.launcher.ui

import androidx.compose.ui.input.key.Key
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertIsNotSelected
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performKeyInput
import com.speedtv.launcher.data.WallpaperId
import com.speedtv.launcher.ui.focus.FocusId
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test

@OptIn(ExperimentalTestApi::class)
class WallpaperPanelTest {
  @get:Rule val composeTestRule = createComposeRule()

  private fun SemanticsNodeInteraction.remoteKey(key: Key) {
    performKeyInput {
      keyDown(key)
      keyUp(key)
    }
    composeTestRule.waitForIdle()
  }

  private fun openWallpaperPanel() {
    composeTestRule.onNodeWithTag("input_hdmi1").remoteKey(Key.DirectionUp)
    composeTestRule.onNodeWithTag("tab_home").remoteKey(Key.DirectionRight)
    composeTestRule.onNodeWithTag("tab_watching").remoteKey(Key.DirectionRight)
    composeTestRule.onNodeWithTag("toolbar_search").remoteKey(Key.DirectionRight)
    composeTestRule.onNodeWithTag("toolbar_widgets").remoteKey(Key.DirectionRight)
    composeTestRule.onNodeWithTag("toolbar_wallpaper").assertIsFocused().remoteKey(Key.DirectionCenter)
    composeTestRule.waitForTag("wallpaper_panel")
  }

  @Test
  fun selection_applies_immediately_while_focus_and_selected_state_remain_separate() {
    val (viewModel, store) = composeTestRule.launchLauncher()
    openWallpaperPanel()

    composeTestRule.onNodeWithTag("wallpaper_spectrum").assertIsFocused().assertIsSelected()
    composeTestRule.onNodeWithTag("wallpaper_quintet").assertIsNotSelected()
    composeTestRule.onNodeWithTag("input_hdmi1").assertDoesNotExist()
    composeTestRule.onNodeWithTag("wallpaper_spectrum").remoteKey(Key.DirectionDown)
    composeTestRule.onNodeWithTag("wallpaper_quintet").assertIsFocused()
    composeTestRule.onNodeWithTag("wallpaper_quintet").remoteKey(Key.DirectionLeft)
    composeTestRule.onNodeWithTag("wallpaper_quintet").assertIsFocused()
    composeTestRule.onNodeWithTag("wallpaper_quintet").remoteKey(Key.DirectionCenter)

    assertEquals(WallpaperId.QUINTET, viewModel.uiState.value.wallpaperId)
    composeTestRule.onNodeWithTag("wallpaper_quintet").assertIsFocused().assertIsSelected()
    composeTestRule.onNodeWithTag("wallpaper_spectrum").assertIsNotSelected()
    composeTestRule.onNodeWithTag("wallpaper_panel").assertExists()
    composeTestRule.waitForIdle()
    assertTrue(store.wallpaperWrites.contains(WallpaperId.QUINTET))

    composeTestRule.onNodeWithTag("wallpaper_quintet").remoteKey(Key.Back)
    composeTestRule.waitForTagToDisappear("wallpaper_panel")
    composeTestRule.onNodeWithTag("toolbar_wallpaper").assertIsFocused()
  }

  @Test
  fun blank_persists_and_becomes_initial_focus_when_panel_reopens() {
    val (viewModel, store) = composeTestRule.launchLauncher(
      preferences = com.speedtv.launcher.data.LauncherPreferences(wallpaperId = WallpaperId.QUINTET),
    )
    openWallpaperPanel()
    composeTestRule.onNodeWithTag("wallpaper_quintet").assertIsFocused().assertIsSelected()

    // Quintet -> Quartet -> Triad -> Duo -> Blank, entirely by remote.
    repeat(4) {
      val focused = viewModel.uiState.value.focusedId as FocusId.WallpaperChoice
      composeTestRule.onNodeWithTag("wallpaper_${focused.id.storageKey}").remoteKey(Key.DirectionDown)
    }
    composeTestRule.onNodeWithTag("wallpaper_graphite").assertIsFocused()
    composeTestRule.onNodeWithTag("wallpaper_graphite").remoteKey(Key.DirectionCenter)
    composeTestRule.onNodeWithTag("wallpaper_graphite").assertIsSelected()
    assertEquals(WallpaperId.GRAPHITE, viewModel.uiState.value.wallpaperId)
    composeTestRule.waitForIdle()
    assertEquals(WallpaperId.GRAPHITE, store.wallpaperWrites.last())

    composeTestRule.onNodeWithTag("wallpaper_graphite").remoteKey(Key.Back)
    composeTestRule.waitForTagToDisappear("wallpaper_panel")
    composeTestRule.onNodeWithTag("toolbar_wallpaper").assertIsFocused().remoteKey(Key.DirectionCenter)
    composeTestRule.waitForTag("wallpaper_panel")
    composeTestRule.onNodeWithTag("wallpaper_graphite").assertIsFocused().assertIsSelected()
  }
}
