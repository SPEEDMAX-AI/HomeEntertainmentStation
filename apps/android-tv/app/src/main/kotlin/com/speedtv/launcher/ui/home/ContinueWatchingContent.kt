package com.speedtv.launcher.ui.home

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import com.speedtv.launcher.data.MediaItem
import com.speedtv.launcher.ui.LauncherAction
import com.speedtv.launcher.ui.components.MediaCard
import com.speedtv.launcher.ui.components.SectionHeading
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
) {
  val d = LocalLauncherDimens.current
  val watchNext = items.take(4)
  val recommended = recommendations.take(4)
  Column(modifier.verticalScroll(rememberScrollState()).padding(vertical = d.focusClearance).testTag("continue_watching")) {
    SectionHeading("Continue watching", "%02d ITEMS%s".format(watchNext.size, if (isStale) " · STALE" else ""))
    Spacer(Modifier.height(d.space4))
    if (watchNext.isEmpty()) {
      Text(
        "Nothing to continue watching",
        style = LauncherTextStyles.body,
        color = TextSecondary,
        modifier = Modifier.testTag("continue_watching_empty"),
      )
    } else {
      MediaRow(watchNext, onAction, "watch_next_card")
    }
    if (recommended.isNotEmpty()) {
      Column(Modifier.testTag("recommended_section")) {
        Spacer(Modifier.height(d.space6))
        SectionHeading("Recommended", "%02d ITEMS%s".format(recommended.size, if (recommendationsStale) " · STALE" else ""))
        Spacer(Modifier.height(d.space4))
        MediaRow(recommended, onAction, "recommended_card")
      }
    }
  }
}

@Composable
private fun MediaRow(
  items: List<MediaItem>,
  onAction: (LauncherAction) -> Unit,
  tagPrefix: String,
) {
  val d = LocalLauncherDimens.current
  Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(d.space5)) {
    repeat(4) { index ->
      val item = items.getOrNull(index)
      if (item == null) {
        Spacer(Modifier.weight(1f))
      } else {
        val sourceTag = (item.sourceProviderId ?: item.source).toCardTag()
        Box(Modifier.weight(1f).testTag("${tagPrefix}_${sourceTag}_${item.id.toCardTag()}")) {
          MediaCard(item, onAction, Modifier.fillMaxWidth())
        }
      }
    }
  }
}

private fun String.toCardTag(): String = map { character ->
  if (character.isLetterOrDigit() || character == '_' || character == '-') character else '_'
}.joinToString("")
