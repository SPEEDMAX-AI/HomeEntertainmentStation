package com.speedtv.launcher.ui.home

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import com.speedtv.launcher.data.MediaItem
import com.speedtv.launcher.ui.LauncherAction
import com.speedtv.launcher.ui.components.MediaCard
import com.speedtv.launcher.ui.components.SectionHeading
import com.speedtv.launcher.ui.theme.LocalLauncherDimens

@Composable
fun ContinueWatchingContent(
  items: List<MediaItem>,
  onAction: (LauncherAction) -> Unit,
  modifier: Modifier = Modifier,
) {
  val d = LocalLauncherDimens.current
  Column(modifier.verticalScroll(rememberScrollState()).padding(vertical = d.focusClearance).testTag("continue_watching")) {
    SectionHeading("Continue watching", "04 ITEMS")
    Spacer(Modifier.height(d.space4))
    Row(horizontalArrangement = Arrangement.spacedBy(d.space5)) {
      items.forEach { item -> MediaCard(item, onAction, Modifier.weight(1f)) }
    }
  }
}
