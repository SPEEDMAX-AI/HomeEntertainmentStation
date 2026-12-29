package com.speedtv.launcher.ui

import android.os.SystemClock
import android.view.KeyEvent
import androidx.activity.ComponentActivity
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performKeyInput
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test

@OptIn(ExperimentalTestApi::class)
class HoldDownNavigationTest {
  @get:Rule val composeTestRule = createAndroidComposeRule<ComponentActivity>()
  private val instrumentation = InstrumentationRegistry.getInstrumentation()

  private fun send(
    action: Int,
    repeatCount: Int = 0,
    downTime: Long? = null,
  ) {
    val now = SystemClock.uptimeMillis()
    instrumentation.sendKeySync(
      KeyEvent(
        downTime ?: now,
        now,
        action,
        KeyEvent.KEYCODE_DPAD_DOWN,
        repeatCount,
      ),
    )
  }

  @Test
  fun short_down_moves_to_dock_without_opening_library() {
    val (viewModel, _) = composeTestRule.launchLauncher()
    send(KeyEvent.ACTION_DOWN)
    send(KeyEvent.ACTION_UP)
    composeTestRule.waitForIdle()
    composeTestRule.onNodeWithTag("dock_netflix").assertIsFocused()
    assertEquals(LauncherOverlay.None, viewModel.uiState.value.overlay)
  }

  @Test
  fun timed_repeated_hold_opens_library_once_and_back_restores_dock() {
    val (viewModel, _) = composeTestRule.launchLauncher()
    val downTime = SystemClock.uptimeMillis()
    send(KeyEvent.ACTION_DOWN, downTime = downTime)
    repeat(7) { index ->
      SystemClock.sleep(90)
      send(KeyEvent.ACTION_DOWN, repeatCount = index + 1, downTime = downTime)
    }
    send(KeyEvent.ACTION_UP, downTime = downTime)
    composeTestRule.waitForTag("app_library")
    assertEquals(LauncherOverlay.AppLibrary, viewModel.uiState.value.overlay)
    composeTestRule.onNodeWithTag("library_netflix").assertIsFocused()

    composeTestRule.onNodeWithTag("library_netflix").performKeyInput {
      keyDown(Key.Back)
      keyUp(Key.Back)
    }
    composeTestRule.waitForTagToDisappear("app_library")
    composeTestRule.onNodeWithTag("dock_library").assertIsFocused()
  }
}
