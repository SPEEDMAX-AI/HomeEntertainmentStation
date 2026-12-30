package com.speedtv.launcher.ui.home

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import com.speedtv.launcher.data.InputSource
import com.speedtv.launcher.data.MediaItem
import com.speedtv.launcher.ui.LauncherAction
import com.speedtv.launcher.ui.components.MediaCard
import com.speedtv.launcher.ui.components.SectionHeading
import com.speedtv.launcher.ui.focus.FocusId
import com.speedtv.launcher.ui.focus.LocalLauncherFocusController
import com.speedtv.launcher.ui.theme.LauncherTextStyles
import com.speedtv.launcher.ui.theme.LocalLauncherDimens
import com.speedtv.launcher.ui.theme.TextSecondary

@Composable
fun ContinueWatchingContent(
  items: List<MediaItem>,
  onAction: (LauncherAction) -> Unit,
  modifier: Modifier = Modifier,
  recommendations: List<MediaItem> = emptyList(),
  isStale: Boolean = false,
  recommendationsStale: Boolean = false,
  focusedId: FocusId? = null,
  inputs: List<InputSource> = emptyList(),
  inputsStale: Boolean = false,
  watchNextTotal: Int = items.size,
  recommendedTotal: Int = recommendations.size,
) {
  val d = LocalLauncherDimens.current
  // Items are already paged by the caller; totals are shown in the headings so
  // the user sees the real count while only a page of cards is composed.
  val watchNext = items
  val recommended = recommendations
  val watchNextListState = rememberLazyListState()
  val recommendedListState = rememberLazyListState()
  val focusController = LocalLauncherFocusController.current

  // Rows are lazy, so an off-screen card has no FocusRequester yet. When focus
  // moves past the fourth card, scroll that row so the target is composed, then
  // apply focus on the next frame. This keeps navigation seamless across the
  // full Watch Next / Recommended lists.
  LaunchedEffect(focusedId, watchNext.map { it.id }, recommended.map { it.id }) {
    val target = focusedId as? FocusId.Media ?: return@LaunchedEffect
    val watchIndex = watchNext.indexOfFirst { it.id == target.id }
    val recommendedIndex = recommended.indexOfFirst { it.id == target.id }
    val listState: LazyListState
    val index: Int
    when {
      watchIndex >= 0 -> {
        listState = watchNextListState
        index = watchIndex
      }
      recommendedIndex >= 0 -> {
        listState = recommendedListState
        index = recommendedIndex
      }
      else -> return@LaunchedEffect
    }
    val visible = listState.layoutInfo.visibleItemsInfo.any { it.index == index }
    if (!visible) {
      // Keep one card of context before the target, like a TV carousel.
      listState.scrollToItem((index - 1).coerceAtLeast(0))
      withFrameNanos { }
      withFrameNanos { }
    }
    focusController.request(FocusId.Media(target.id))
  }

  Column(
    modifier
      .verticalScroll(rememberScrollState())
      .padding(top = d.focusClearance, bottom = d.space4)
      .testTag("continue_watching"),
  ) {
    SectionHeading("Continue watching", "%02d ITEMS%s".format(watchNextTotal, if (isStale) " · STALE" else ""))
    Spacer(Modifier.height(d.space4))
    if (watchNext.isEmpty()) {
      Text(
        "Nothing to continue watching",
        style = LauncherTextStyles.body,
        color = TextSecondary,
        modifier = Modifier.testTag("continue_watching_empty"),
      )
    } else {
      MediaRow(watchNext, watchNextListState, "watch_next_card", "watch_next_row", onAction)
    }
    // Order keeps Continue watching and Recommended on the first screen; Inputs
    // follows directly below them instead of pushing Recommended off-screen.
    if (recommended.isNotEmpty()) {
      Column(Modifier.testTag("recommended_section")) {
        Spacer(Modifier.height(d.space6))
        SectionHeading("Recommended", "%02d ITEMS%s".format(recommendedTotal, if (recommendationsStale) " · STALE" else ""))
        Spacer(Modifier.height(d.space4))
        MediaRow(recommended, recommendedListState, "recommended_card", "recommended_row", onAction)
      }
    }
    if (inputs.isNotEmpty()) {
      Spacer(Modifier.height(d.space6))
      InputsSection(inputs, onAction, Modifier.fillMaxWidth().testTag("inputs_section"), isStale = inputsStale)
    }
  }
}

@Composable
private fun MediaRow(
  items: List<MediaItem>,
  listState: LazyListState,
  tagPrefix: String,
  rowTag: String,
  onAction: (LauncherAction) -> Unit,
) {
  val d = LocalLauncherDimens.current
  BoxWithConstraints(Modifier.fillMaxWidth()) {
    // Four equal 16:9 cards per screen width; extra cards scroll horizontally.
    val cardWidth = (maxWidth - d.space5 * 3) / 4
    LazyRow(
      state = listState,
      modifier = Modifier.fillMaxWidth().testTag(rowTag),
      horizontalArrangement = Arrangement.spacedBy(d.space5),
    ) {
      itemsIndexed(items, key = { _, item -> item.id }) { _, item ->
        val sourceTag = (item.sourceProviderId ?: item.source).toCardTag()
        Box(Modifier.width(cardWidth).testTag("${tagPrefix}_${sourceTag}_${item.id.toCardTag()}")) {
          MediaCard(item, onAction, Modifier.fillMaxWidth())
        }
      }
    }
  }
}

private fun String.toCardTag(): String = map { character ->
  if (character.isLetterOrDigit() || character == '_' || character == '-') character else '_'
}.joinToString("")
