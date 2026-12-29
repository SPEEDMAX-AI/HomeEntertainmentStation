package com.speedtv.launcher.ui.home

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollToIndex
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.width
import com.speedtv.launcher.data.LauncherCatalog
import com.speedtv.launcher.data.MediaKind
import com.speedtv.launcher.data.MediaItem
import com.speedtv.launcher.ui.theme.LauncherDimens
import com.speedtv.launcher.ui.theme.LocalLauncherDimens
import com.speedtv.launcher.ui.theme.SpeedTvTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test

class ContinueWatchingContentTest {
  @get:Rule val composeTestRule = createComposeRule()

  private fun media(id: String, kind: MediaKind = MediaKind.CONTINUE_WATCHING): MediaItem =
    LauncherCatalog.continueWatching.first().copy(
      id = id,
      title = id,
      sourceProviderId = "qa",
      kind = kind,
    )

  private fun show(
    items: List<MediaItem>,
    recommendations: List<MediaItem> = emptyList(),
    scale: Float = 1f,
  ) {
    val canvas = 1920.dp * scale
    composeTestRule.setContent {
      CompositionLocalProvider(LocalLauncherDimens provides LauncherDimens(scale)) {
        SpeedTvTheme {
          Box(Modifier.requiredSize(canvas, 1080.dp * scale)) {
            ContinueWatchingContent(
              items = items,
              recommendations = recommendations,
              onAction = {},
              modifier = Modifier.fillMaxWidth().testTag("continue_subject"),
            )
          }
        }
      }
    }
    composeTestRule.waitForIdle()
  }

  private fun width(tag: String) = composeTestRule.onNodeWithTag(tag)
    .getUnclippedBoundsInRoot().width.value

  @Test
  fun one_watch_next_and_two_recommendations_keep_fixed_four_column_widths() {
    show(
      items = listOf(media("one")),
      recommendations = listOf(
        media("rec-one", MediaKind.RECOMMENDATION),
        media("rec-two", MediaKind.RECOMMENDATION),
      ),
    )

    composeTestRule.onNodeWithText("01 ITEMS").assertExists()
    composeTestRule.onNodeWithText("02 ITEMS").assertExists()
    composeTestRule.onNodeWithTag("recommended_section").assertExists()
    val expectedSlot = (1920f - 3f * 20f) / 4f
    assertEquals(expectedSlot, width("watch_next_card_qa_one"), .15f)
    assertEquals(expectedSlot, width("recommended_card_qa_rec-one"), .15f)
    assertEquals(expectedSlot, width("recommended_card_qa_rec-two"), .15f)
    val subject = composeTestRule.onNodeWithTag("continue_subject").getUnclippedBoundsInRoot()
    val single = composeTestRule.onNodeWithTag("watch_next_card_qa_one").getUnclippedBoundsInRoot()
    assertTrue("One card must leave three empty slots", single.right < subject.right)
  }

  @Test
  fun empty_section_is_honest_and_recommended_is_absent_without_real_items() {
    show(emptyList())

    composeTestRule.onNodeWithText("00 ITEMS").assertExists()
    composeTestRule.onNodeWithTag("continue_watching_empty").assertExists()
    composeTestRule.onNodeWithTag("recommended_section").assertDoesNotExist()
    composeTestRule.onAllNodesWithTag("watch_next_card_qa_one").assertCountEquals(0)
  }

  @Test
  fun more_than_four_items_scroll_in_the_lazy_row_and_four_k_slots_scale_exactly_twice() {
    show(
      items = (1..6).map { media("item-$it") },
      scale = 2f,
    )

    composeTestRule.onNodeWithText("06 ITEMS").assertExists()
    (1..4).forEach { index ->
      composeTestRule.onNodeWithTag("watch_next_card_qa_item-$index").assertExists()
    }
    // Lazy row composes the visible cards first; the fifth is reachable by scrolling.
    val expectedFourKSlot = (3840f - 3f * 40f) / 4f
    assertEquals(930f, expectedFourKSlot)
    assertEquals(expectedFourKSlot, width("watch_next_card_qa_item-1"), .15f)
    composeTestRule.onNodeWithTag("watch_next_card_qa_item-5").assertDoesNotExist()
    composeTestRule.onNodeWithTag("watch_next_row").performScrollToIndex(4)
    composeTestRule.waitForIdle()
    composeTestRule.onNodeWithTag("watch_next_card_qa_item-5").assertExists()
    assertEquals(expectedFourKSlot, width("watch_next_card_qa_item-5"), .15f)
  }
}
