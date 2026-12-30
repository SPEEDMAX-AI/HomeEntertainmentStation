package com.speedtv.launcher.ui

import android.os.SystemClock
import android.view.KeyEvent
import androidx.activity.ComponentActivity
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performKeyInput
import androidx.lifecycle.Lifecycle
import androidx.test.platform.app.InstrumentationRegistry
import com.speedtv.launcher.data.WidgetId
import com.speedtv.launcher.ui.focus.FocusId
import com.speedtv.launcher.ui.focus.testTag
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test

@OptIn(ExperimentalTestApi::class)
class WidgetMoveRemoteTest {
  @get:Rule val composeTestRule = createAndroidComposeRule<ComponentActivity>()
  private val instrumentation = InstrumentationRegistry.getInstrumentation()
  private val initialOrder = listOf(
    WidgetId.WEATHER,
    WidgetId.PHOTO_GALLERY,
    WidgetId.MINI_CLOCK,
    WidgetId.CALENDAR,
  )

  private fun SemanticsNodeInteraction.remoteKey(key: Key) {
    performKeyInput {
      keyDown(key)
      keyUp(key)
    }
    composeTestRule.waitForIdle()
  }

  private fun choiceTag(id: WidgetId) = FocusId.WidgetChoice(id).testTag()

  private fun moveTag(id: WidgetId, active: Boolean): String {
    val suffix = id.storageKey.removePrefix("widget-").replace('-', '_')
    return if (active) "widget_move_active_$suffix" else "widget_move_enabled_$suffix"
  }

  private fun openWidgetPanel() {
    composeTestRule.onNodeWithTag("tab_home").remoteKey(Key.DirectionUp)
    composeTestRule.onNodeWithTag("tab_home").remoteKey(Key.DirectionRight)
    composeTestRule.onNodeWithTag("tab_watching").remoteKey(Key.DirectionRight)
    composeTestRule.onNodeWithTag("toolbar_search").remoteKey(Key.DirectionRight)
    composeTestRule.onNodeWithTag("toolbar_widgets").assertIsFocused().remoteKey(Key.DirectionCenter)
    composeTestRule.waitForTag("settings_panel")
  }

  private fun pickupWithRight(id: WidgetId) {
    composeTestRule.onNodeWithTag(choiceTag(id)).assertIsFocused().remoteKey(Key.DirectionRight)
    composeTestRule.waitForTag(moveTag(id, active = true))
  }

  private fun sendCenter(action: Int, downTime: Long? = null) {
    val now = SystemClock.uptimeMillis()
    instrumentation.sendKeySync(
      KeyEvent(downTime ?: now, now, action, KeyEvent.KEYCODE_DPAD_CENTER, 0),
    )
  }

  @Test
  fun right_pickup_live_move_drop_and_panel_grouping_follow_real_remote_keys() {
    val harness = composeTestRule.launchLauncherWithLayout(initialOrder)
    val vm = harness.viewModel
    openWidgetPanel()

    composeTestRule.onNodeWithText("ON HOME · 4").assertExists()
    composeTestRule.onNodeWithText("AVAILABLE · 8").assertExists()
    val enabledBounds = initialOrder.map { composeTestRule.onNodeWithTag(choiceTag(it)).getUnclippedBoundsInRoot() }
    assertTrue(enabledBounds.zipWithNext().all { (a, b) -> a.top < b.top })

    composeTestRule.onNodeWithTag(choiceTag(WidgetId.WEATHER)).remoteKey(Key.DirectionDown)
    pickupWithRight(WidgetId.PHOTO_GALLERY)
    assertEquals(WidgetId.PHOTO_GALLERY, vm.uiState.value.widgetMove?.draggedId)

    composeTestRule.onNodeWithTag(choiceTag(WidgetId.PHOTO_GALLERY)).remoteKey(Key.DirectionDown)
    val draft = listOf(WidgetId.WEATHER, WidgetId.MINI_CLOCK, WidgetId.PHOTO_GALLERY, WidgetId.CALENDAR)
    assertEquals(draft, vm.uiState.value.enabledWidgetIds)
    composeTestRule.onNodeWithTag(choiceTag(WidgetId.PHOTO_GALLERY)).assertIsFocused()
    composeTestRule.onNodeWithTag("widget_move_hint").assertTextEquals("MOVING · ↑ ↓ REORDER · ENTER DROP · BACK CANCEL")

    composeTestRule.onNodeWithTag(choiceTag(WidgetId.PHOTO_GALLERY)).remoteKey(Key.DirectionCenter)
    composeTestRule.waitUntil(5_000) {
      vm.uiState.value.persistedWidgetIds == draft &&
        vm.uiState.value.widgetLayoutSave.status == LayoutSaveStatus.SAVED
    }
    assertNull(vm.uiState.value.widgetMove)
    assertEquals(1L, vm.uiState.value.widgetLayoutRevision)
    composeTestRule.onNodeWithTag(moveTag(WidgetId.PHOTO_GALLERY, active = false)).assertExists()
    composeTestRule.onNodeWithTag("widget_layout_save").assertExists()

    composeTestRule.onNodeWithTag(choiceTag(WidgetId.PHOTO_GALLERY)).remoteKey(Key.Back)
    composeTestRule.waitForTagToDisappear("settings_panel")
    composeTestRule.onNodeWithTag("toolbar_widgets").assertIsFocused()
  }

  @Test
  fun back_cancels_restores_original_then_second_back_closes_panel() {
    val harness = composeTestRule.launchLauncherWithLayout(initialOrder)
    val vm = harness.viewModel
    openWidgetPanel()
    composeTestRule.onNodeWithTag(choiceTag(WidgetId.WEATHER)).remoteKey(Key.DirectionDown)
    pickupWithRight(WidgetId.PHOTO_GALLERY)
    composeTestRule.onNodeWithTag(choiceTag(WidgetId.PHOTO_GALLERY)).remoteKey(Key.DirectionDown)
    assertTrue(vm.uiState.value.enabledWidgetIds != initialOrder)

    composeTestRule.onNodeWithTag(choiceTag(WidgetId.PHOTO_GALLERY)).remoteKey(Key.Back)
    composeTestRule.waitUntil(5_000) {
      vm.uiState.value.persistedWidgetIds == initialOrder &&
        vm.uiState.value.widgetLayoutSave.status == LayoutSaveStatus.SAVED
    }
    assertEquals(initialOrder, vm.uiState.value.enabledWidgetIds)
    assertNull(vm.uiState.value.widgetMove)
    composeTestRule.onNodeWithTag(choiceTag(WidgetId.PHOTO_GALLERY)).assertIsFocused()
    composeTestRule.onNodeWithTag("settings_panel").assertExists()

    composeTestRule.onNodeWithTag(choiceTag(WidgetId.PHOTO_GALLERY)).remoteKey(Key.Back)
    composeTestRule.waitForTagToDisappear("settings_panel")
    composeTestRule.onNodeWithTag("toolbar_widgets").assertIsFocused()
  }

  @Test
  fun timed_long_center_picks_up_and_center_drops_without_removing_widget() {
    val order = initialOrder.take(2)
    val harness = composeTestRule.launchLauncherWithLayout(order)
    val vm = harness.viewModel
    openWidgetPanel()
    composeTestRule.onNodeWithTag(choiceTag(WidgetId.WEATHER)).assertIsFocused()

    val downTime = SystemClock.uptimeMillis()
    sendCenter(KeyEvent.ACTION_DOWN, downTime)
    SystemClock.sleep(650L)
    sendCenter(KeyEvent.ACTION_UP, downTime)
    composeTestRule.waitForTag(moveTag(WidgetId.WEATHER, active = true))
    assertEquals(order, vm.uiState.value.enabledWidgetIds)
    assertEquals(WidgetId.WEATHER, vm.uiState.value.widgetMove?.draggedId)

    composeTestRule.onNodeWithTag(choiceTag(WidgetId.WEATHER)).remoteKey(Key.DirectionCenter)
    composeTestRule.waitUntil(5_000) {
      vm.uiState.value.widgetLayoutSave.status == LayoutSaveStatus.SAVED
    }
    assertEquals(order, vm.uiState.value.enabledWidgetIds)
    assertNull(vm.uiState.value.widgetMove)
    composeTestRule.onNodeWithTag(choiceTag(WidgetId.WEATHER)).assertIsFocused()
  }

  @Test
  fun right_on_available_row_is_noop_and_normal_center_still_adds() {
    val harness = composeTestRule.launchLauncherWithLayout(listOf(WidgetId.WEATHER))
    val vm = harness.viewModel
    openWidgetPanel()
    composeTestRule.onNodeWithTag(choiceTag(WidgetId.WEATHER)).remoteKey(Key.DirectionDown)
    composeTestRule.onNodeWithTag(choiceTag(WidgetId.CALENDAR)).assertIsFocused().remoteKey(Key.DirectionRight)

    assertNull(vm.uiState.value.widgetMove)
    composeTestRule.onNodeWithTag(moveTag(WidgetId.CALENDAR, active = true)).assertDoesNotExist()
    composeTestRule.onNodeWithTag(choiceTag(WidgetId.CALENDAR)).remoteKey(Key.DirectionCenter)
    composeTestRule.waitUntil(5_000) {
      vm.uiState.value.persistedWidgetIds == listOf(WidgetId.WEATHER, WidgetId.CALENDAR)
    }
    assertEquals(listOf(WidgetId.WEATHER, WidgetId.CALENDAR), vm.uiState.value.enabledWidgetIds)
  }

  @Test
  fun capability_off_blocks_pickup_and_hides_reorder_hint() {
    val harness = composeTestRule.launchLauncherWithLayout(initialOrder, canReorder = false)
    val vm = harness.viewModel
    openWidgetPanel()
    composeTestRule.onNodeWithText("↑ ↓  Choose    ENTER  Add / remove").assertExists()
    composeTestRule.onNodeWithTag(choiceTag(WidgetId.WEATHER)).remoteKey(Key.DirectionRight)

    assertNull(vm.uiState.value.widgetMove)
    composeTestRule.onNodeWithTag(moveTag(WidgetId.WEATHER, active = true)).assertDoesNotExist()
    composeTestRule.onNodeWithTag("widget_layout_save").assertDoesNotExist()
  }

  @Test
  fun activity_stop_cancels_move_and_commits_restored_order() {
    val harness = composeTestRule.launchLauncherWithLayout(initialOrder)
    val vm = harness.viewModel
    openWidgetPanel()
    composeTestRule.onNodeWithTag(choiceTag(WidgetId.WEATHER)).remoteKey(Key.DirectionDown)
    pickupWithRight(WidgetId.PHOTO_GALLERY)
    composeTestRule.onNodeWithTag(choiceTag(WidgetId.PHOTO_GALLERY)).remoteKey(Key.DirectionDown)
    assertTrue(vm.uiState.value.enabledWidgetIds != initialOrder)

    composeTestRule.activityRule.scenario.moveToState(Lifecycle.State.CREATED)
    composeTestRule.waitUntil(5_000) {
      vm.uiState.value.persistedWidgetIds == initialOrder &&
        vm.uiState.value.widgetLayoutSave.status == LayoutSaveStatus.SAVED
    }
    assertEquals(initialOrder, vm.uiState.value.enabledWidgetIds)
    assertNull(vm.uiState.value.widgetMove)

    composeTestRule.activityRule.scenario.moveToState(Lifecycle.State.RESUMED)
    composeTestRule.waitForTag("settings_panel")
    composeTestRule.onNodeWithTag(choiceTag(WidgetId.PHOTO_GALLERY)).assertIsFocused()
  }
}
