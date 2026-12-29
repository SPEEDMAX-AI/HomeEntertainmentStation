package com.speedtv.launcher.ui.home

import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import com.speedtv.launcher.data.InputSource
import com.speedtv.launcher.ui.LauncherAction
import com.speedtv.launcher.ui.components.InputCard
import com.speedtv.launcher.ui.components.SectionHeading
import com.speedtv.launcher.ui.theme.LocalLauncherDimens

@Composable
fun InputsSection(
  inputs: List<InputSource>,
  onAction: (LauncherAction) -> Unit,
  modifier: Modifier = Modifier,
  isStale: Boolean = false,
) {
  if (inputs.isEmpty()) return
  val d = LocalLauncherDimens.current
  BoxWithConstraints(modifier.testTag("inputs_section")) {
    // Match Continue Watching exactly: four equal 16:9 cards per full row,
    // same space5 gap, with additional sources horizontally scrollable.
    val cardWidth = (maxWidth - d.space5 * 3) / 4
    Column {
      SectionHeading("Inputs", "%02d SOURCES%s".format(inputs.size, if (isStale) " · STALE" else ""))
      Spacer(Modifier.height(d.space4))
      Row(
        Modifier.horizontalScroll(rememberScrollState()),
        horizontalArrangement = Arrangement.spacedBy(d.space5),
      ) {
        inputs.forEach { input -> InputCard(input, onAction, Modifier.width(cardWidth)) }
      }
    }
  }
}
