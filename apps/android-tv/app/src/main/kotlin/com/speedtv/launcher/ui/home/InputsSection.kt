package com.speedtv.launcher.ui.home

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.height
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
) {
  val d = LocalLauncherDimens.current
  Column(modifier.testTag("inputs_section")) {
    SectionHeading("Inputs", "02 SOURCES")
    Spacer(Modifier.height(d.space3))
    Row(horizontalArrangement = Arrangement.spacedBy(d.space3)) {
      inputs.forEach { input -> InputCard(input, onAction, Modifier.weight(1f)) }
    }
  }
}
