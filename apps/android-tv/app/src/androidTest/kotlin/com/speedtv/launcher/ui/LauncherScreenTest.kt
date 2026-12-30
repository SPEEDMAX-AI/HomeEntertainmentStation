package com.speedtv.launcher.ui

import androidx.compose.ui.input.key.Key
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertContentDescriptionEquals
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertIsNotSelected
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.unit.height
import androidx.compose.ui.unit.width
import com.speedtv.launcher.data.HomeTab
import com.speedtv.launcher.data.LauncherCatalog
import com.speedtv.launcher.ui.focus.FocusId
import com.speedtv.launcher.ui.focus.SettingsSection
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test

@OptIn(ExperimentalTestApi::class)
class LauncherScreenTest {
  @get:Rule val composeTestRule = createComposeRule()

  private fun SemanticsNodeInteraction.remoteKey(key: Key) {
    performKeyInput {
      keyDown(key)
      keyUp(key)
    }
    composeTestRule.waitForIdle()
  }

  private fun tagPrefix(prefix: String) = SemanticsMatcher("TestTag starts with $prefix") { node ->
    node.config.getOrNull(SemanticsProperties.TestTag)?.startsWith(prefix) == true
  }

  @Test
  fun default_home_is_wallpaper_only_with_toolbar_dock_and_no_inputs_or_empty_widgets() {
    composeTestRule.launchLauncher()

    composeTestRule.onNodeWithTag("tab_home").assertIsSelected().assertIsFocused()
    composeTestRule.onNodeWithTag("tab_watching").assertIsNotSelected()
    composeTestRule.onNodeWithTag("input_hdmi1").assertDoesNotExist()
    composeTestRule.onNodeWithTag("inputs_section").assertDoesNotExist()
    composeTestRule.onNodeWithTag("dock").assertExists()
    composeTestRule.onNodeWithTag("widgets_section").assertDoesNotExist()
    composeTestRule.onNodeWithTag("continue_watching").assertDoesNotExist()
  }

  @Test
  fun tab_focus_auto_switches_continue_watching_holds_inputs_and_home_center_stays_on_tab() {
    composeTestRule.launchLauncher()

    composeTestRule.onNodeWithTag("tab_home").assertIsFocused()
    composeTestRule.onNodeWithTag("tab_home").remoteKey(Key.DirectionRight)
    composeTestRule.waitForTag("continue_watching")
    composeTestRule.onNodeWithTag("tab_watching").assertIsFocused().assertIsSelected()
    // Inputs now live on the Continue Watching tab, below Continue watching.
    composeTestRule.onNodeWithTag("inputs_section").assertExists()
    composeTestRule.onNodeWithTag("input_hdmi1")
      .assertContentDescriptionEquals("HDMI 1, PlayStation 5, Playing")
      .assert(SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.Button))
    composeTestRule.onNodeWithTag("widgets_section").assertDoesNotExist()
    LauncherCatalog.continueWatching.forEach { item ->
      composeTestRule.onNodeWithTag("media_${item.id}").assertExists()
    }
    composeTestRule.onAllNodes(tagPrefix("media_")).assertCountEquals(4)

    val cards = LauncherCatalog.continueWatching.map {
      composeTestRule.onNodeWithTag("media_${it.id}").getUnclippedBoundsInRoot()
    }
    assertTrue(cards.zipWithNext().all { (a, b) -> a.right <= b.left })
    assertTrue(cards.all { kotlin.math.abs(it.top.value - cards.first().top.value) < .1f })
    cards.forEach { card ->
      assertEquals(16f / 9f, card.width.value / card.height.value, .02f)
    }

    composeTestRule.onNodeWithTag("tab_watching").remoteKey(Key.DirectionCenter)
    composeTestRule.onNodeWithTag("media_dune").assertIsFocused()
    composeTestRule.onNodeWithTag("media_dune").remoteKey(Key.DirectionUp)
    composeTestRule.onNodeWithTag("tab_watching").assertIsFocused()
    composeTestRule.onNodeWithTag("tab_watching").remoteKey(Key.DirectionLeft)
    composeTestRule.waitForTagToDisappear("continue_watching")
    composeTestRule.onNodeWithTag("tab_home").assertIsFocused().assertIsSelected()
    // Empty Home has no content to enter, so focus stays on the Home tab.
    composeTestRule.onNodeWithTag("tab_home").remoteKey(Key.DirectionCenter)
    composeTestRule.onNodeWithTag("tab_home").assertIsFocused()

    // Continue Watching: Down from the first media card reaches the Inputs row.
    composeTestRule.onNodeWithTag("tab_home").remoteKey(Key.DirectionRight)
    composeTestRule.waitForTag("continue_watching")
    composeTestRule.onNodeWithTag("tab_watching").remoteKey(Key.DirectionCenter)
    composeTestRule.onNodeWithTag("media_dune").assertIsFocused().remoteKey(Key.DirectionDown)
    composeTestRule.onNodeWithTag("input_hdmi1").assertIsFocused()
    composeTestRule.onNodeWithTag("input_hdmi2").assertExists()
  }

  @Test
  fun toolbar_remote_order_is_exact_and_clamps_at_both_ends() {
    val (viewModel, _) = composeTestRule.launchLauncher()
    viewModel.onAction(LauncherAction.FocusChanged(FocusId.TabHome))
    composeTestRule.waitForIdle()
    val order = listOf(
      "tab_home", "tab_watching", "toolbar_search",
      "toolbar_widgets", "toolbar_wallpaper", "toolbar_settings",
    )

    composeTestRule.onNodeWithTag("tab_home").remoteKey(Key.DirectionLeft)
    composeTestRule.onNodeWithTag("tab_home").assertIsFocused()
    order.dropLast(1).forEachIndexed { index, tag ->
      composeTestRule.onNodeWithTag(tag).remoteKey(Key.DirectionRight)
      composeTestRule.onNodeWithTag(order[index + 1]).assertIsFocused()
    }
    composeTestRule.onNodeWithTag("toolbar_settings").remoteKey(Key.DirectionRight)
    composeTestRule.onNodeWithTag("toolbar_settings").assertIsFocused()
    assertEquals(HomeTab.CONTINUE_WATCHING, viewModel.uiState.value.selectedTab)
  }

  @Test
  fun dock_is_pinned_to_bottom_expands_on_focus_and_follows_seven_tile_order() {
    composeTestRule.launchLauncher()
    val root = composeTestRule.onNodeWithTag("tv_root").getUnclippedBoundsInRoot()
    val collapsed = composeTestRule.onNodeWithTag("dock").getUnclippedBoundsInRoot()
    // Lifted slightly off the physical bottom edge for comfortable breathing room.
    val bottomGap = 12f * root.height.value / 800f
    val dockBottom = root.bottom.value - bottomGap
    assertEquals(dockBottom, collapsed.bottom.value, 1.5f)

    // Empty Home: Down from the toolbar tab goes straight to the first Dock tile.
    composeTestRule.onNodeWithTag("tab_home").remoteKey(Key.DirectionDown)
    composeTestRule.onNodeWithTag("dock_netflix").assertIsFocused()
    // Artwork-only tiles: names are accessibility labels, not drawn text.
    composeTestRule.onNodeWithTag("dock_netflix").assertExists()
    composeTestRule.onNodeWithTag("dock_library").assertExists()

    val dockIds = LauncherCatalog.dockApps.map { "dock_${it.id}" } + "dock_library"
    dockIds.dropLast(1).forEachIndexed { index, tag ->
      composeTestRule.onNodeWithTag(tag).remoteKey(Key.DirectionRight)
      composeTestRule.onNodeWithTag(dockIds[index + 1]).assertIsFocused()
    }
    composeTestRule.onNodeWithTag("dock_library").remoteKey(Key.DirectionRight)
    composeTestRule.onNodeWithTag("dock_library").assertIsFocused()
    val expanded = composeTestRule.onNodeWithTag("dock").getUnclippedBoundsInRoot()
    // The Dock keeps its bottom gap and tile height when focus moves across it.
    assertEquals(dockBottom, expanded.bottom.value, 1.5f)
    assertEquals(collapsed.height.value, expanded.height.value, .5f)

    composeTestRule.onNodeWithTag("dock_library").remoteKey(Key.DirectionUp)
    composeTestRule.onNodeWithTag("tab_home").assertIsFocused()
    val recollapsed = composeTestRule.onNodeWithTag("dock").getUnclippedBoundsInRoot()
    assertEquals(dockBottom, recollapsed.bottom.value, 1.5f)
    assertEquals(collapsed.height.value, recollapsed.height.value, .5f)
  }

  @Test
  fun app_library_has_19_apps_traps_focus_and_back_restores_dock() {
    val (viewModel, _) = composeTestRule.launchLauncher()
    viewModel.onAction(LauncherAction.OpenAppLibrary)
    composeTestRule.waitForTag("app_library")

    composeTestRule.onNodeWithTag("library_netflix").assertIsFocused()
    LauncherCatalog.libraryApps.forEach { app ->
      composeTestRule.onNodeWithTag("library_${app.id}").assertExists()
    }
    // Nineteen app nodes plus the separate Close control share this prefix.
    composeTestRule.onAllNodes(tagPrefix("library_")).assertCountEquals(20)
    composeTestRule.onNodeWithTag("input_hdmi1").assertDoesNotExist()
    composeTestRule.onNodeWithText("All apps").assertExists()
    composeTestRule.onNodeWithText("19").assertExists()

    composeTestRule.onNodeWithTag("library_netflix").remoteKey(Key.DirectionRight)
    composeTestRule.onNodeWithTag("library_youtube").assertIsFocused()
    composeTestRule.onNodeWithTag("library_youtube").remoteKey(Key.DirectionCenter)
    composeTestRule.onNodeWithText("Opening YouTube").assertExists()
    composeTestRule.onNodeWithTag("app_library").assertExists()

    composeTestRule.onNodeWithTag("library_youtube").remoteKey(Key.Back)
    composeTestRule.waitForTagToDisappear("app_library")
    composeTestRule.onNodeWithTag("dock_library").assertIsFocused()
  }

  @Test
  fun search_settings_and_input_activation_expose_local_feedback() {
    composeTestRule.launchLauncher()
    composeTestRule.onNodeWithTag("tab_home").assertIsFocused().remoteKey(Key.DirectionRight)
    composeTestRule.onNodeWithTag("tab_watching").remoteKey(Key.DirectionRight)
    composeTestRule.onNodeWithTag("toolbar_search").assertIsFocused().remoteKey(Key.DirectionCenter)
    composeTestRule.onNodeWithText("Search is not available in this mock").assertExists()

    composeTestRule.onNodeWithTag("toolbar_search").remoteKey(Key.DirectionRight)
    composeTestRule.onNodeWithTag("toolbar_widgets").remoteKey(Key.DirectionRight)
    composeTestRule.onNodeWithTag("toolbar_wallpaper").remoteKey(Key.DirectionRight)
    composeTestRule.onNodeWithTag("toolbar_settings").assertIsFocused().remoteKey(Key.DirectionCenter)
    composeTestRule.waitForTag("settings_panel")
    composeTestRule.onNodeWithTag("settings_action_system").assertIsFocused()
    composeTestRule.onNodeWithTag("settings_health_home_redirect").assertExists()
    composeTestRule.onNodeWithTag("settings_health_tv_listings").assertExists()
    composeTestRule.onNodeWithTag("settings_health_usage_access").assertExists()
    composeTestRule.onNodeWithTag("settings_health_notification_listener").assertExists()
    composeTestRule.onNodeWithTag("settings_health_device_owner").assertExists()
    // Left/Right never escape the panel; Up reaches the section tabs, which switch sections.
    composeTestRule.onNodeWithTag("settings_action_system").remoteKey(Key.DirectionLeft)
    composeTestRule.onNodeWithTag("settings_action_system").assertIsFocused()
    composeTestRule.onNodeWithTag("settings_action_system").remoteKey(Key.DirectionRight)
    composeTestRule.onNodeWithTag("settings_action_system").assertIsFocused()
    composeTestRule.onNodeWithTag("settings_action_system").remoteKey(Key.DirectionUp)
    composeTestRule.onNodeWithTag("settings_tab_health").assertIsFocused().assertIsSelected()
    composeTestRule.onNodeWithTag("settings_tab_health").remoteKey(Key.DirectionLeft)
    composeTestRule.onNodeWithTag("settings_tab_widgets").assertIsFocused().assertIsSelected()
    composeTestRule.onNodeWithTag("settings_tab_widgets").remoteKey(Key.DirectionRight)
    composeTestRule.onNodeWithTag("settings_tab_health").assertIsFocused().assertIsSelected()
    composeTestRule.onNodeWithTag("settings_tab_health").remoteKey(Key.DirectionRight)
    composeTestRule.onNodeWithTag("settings_tab_integrations").assertIsFocused().assertIsSelected()
    composeTestRule.onNodeWithTag("settings_tab_integrations").remoteKey(Key.DirectionDown)
    composeTestRule.onNodeWithTag("settings_integration_tmdb").assertIsFocused()
    composeTestRule.onNodeWithText("TMDB API key", substring = true).assertExists()
    composeTestRule.onNodeWithTag("settings_integration_tmdb").remoteKey(Key.Back)
    composeTestRule.waitForTagToDisappear("settings_panel")
    composeTestRule.onNodeWithTag("toolbar_settings").assertIsFocused()

    listOf(
      "toolbar_settings", "toolbar_wallpaper", "toolbar_widgets", "toolbar_search", "tab_watching",
    ).forEach { focused -> composeTestRule.onNodeWithTag(focused).remoteKey(Key.DirectionLeft) }
    composeTestRule.onNodeWithTag("tab_home").remoteKey(Key.DirectionCenter)
    composeTestRule.onNodeWithTag("tab_home").assertIsFocused()
    // Inputs are reachable on Continue Watching: one Down from the first media card.
    composeTestRule.onNodeWithTag("tab_home").remoteKey(Key.DirectionRight)
    composeTestRule.waitForTag("continue_watching")
    composeTestRule.onNodeWithTag("tab_watching").remoteKey(Key.DirectionCenter)
    composeTestRule.onNodeWithTag("media_dune").assertIsFocused().remoteKey(Key.DirectionDown)
    composeTestRule.onNodeWithTag("input_hdmi1").assertIsFocused().remoteKey(Key.DirectionCenter)
    composeTestRule.onNodeWithText("Switching to HDMI 1 · PlayStation 5").assertExists()
  }

  @Test
  fun toolbar_wifi_reflects_connectivity_state() {
    val (vm, _) = composeTestRule.launchLauncher()
    composeTestRule.onNodeWithContentDescription("Network connected").assertExists()
    vm.onAction(LauncherAction.UpdateNetworkStatus(false))
    composeTestRule.waitForIdle()
    composeTestRule.onNodeWithContentDescription("Network disconnected").assertExists()
    composeTestRule.onNodeWithContentDescription("Network connected").assertDoesNotExist()
    vm.onAction(LauncherAction.UpdateNetworkStatus(true))
    composeTestRule.waitForIdle()
    composeTestRule.onNodeWithContentDescription("Network connected").assertExists()
  }

  @Test
  fun accessibility_semantic_click_opens_settings_hub_on_widgets_section() {
    val (viewModel, _) = composeTestRule.launchLauncher()
    composeTestRule.onNodeWithTag("toolbar_widgets").performClick()
    composeTestRule.waitForTag("settings_panel")
    assertEquals(
      LauncherOverlay.SettingsPanel(SettingsSection.WIDGETS, FocusId.ToolbarWidgets),
      viewModel.uiState.value.overlay,
    )
    composeTestRule.onNodeWithTag("settings_tab_widgets").assertIsSelected()
  }
}
