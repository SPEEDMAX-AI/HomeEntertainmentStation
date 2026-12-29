package com.speedtv.launcher.ui.home

import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import com.speedtv.launcher.clock.ClockSnapshot
import com.speedtv.launcher.data.InputSource
import com.speedtv.launcher.data.WidgetDefinition
import com.speedtv.launcher.ui.LauncherAction
import com.speedtv.launcher.ui.components.SectionHeading
import com.speedtv.launcher.ui.home.widgets.WidgetCard
import com.speedtv.launcher.ui.home.widgets.WidgetGridLayout
import com.speedtv.launcher.ui.home.widgets.WidgetGridPlanner
import com.speedtv.launcher.ui.theme.LocalLauncherDimens

@Composable
fun HomeContent(
  inputs: List<InputSource>,
  widgets: List<WidgetDefinition>,
  clock: ClockSnapshot?,
  onAction: (LauncherAction) -> Unit,
  modifier: Modifier = Modifier,
  inputsStale: Boolean = false,
) {
  val d = LocalLauncherDimens.current
  // Extra bottom padding lets the final Widgets row scroll fully clear of the
  // viewport edge, ending cleanly above the pinned Dock rather than being cut.
  BoxWithConstraints(
    modifier
      .verticalScroll(rememberScrollState())
      .padding(top = d.focusClearance, bottom = d.space4)
      .testTag("home_content"),
  ) {
    Column {
      InputsSection(inputs, onAction, Modifier.fillMaxWidth(), isStale = inputsStale)
      if (widgets.isNotEmpty()) {
        if (inputs.isNotEmpty()) Spacer(Modifier.height(d.space6))
        SectionHeading("Widgets", "%02d ACTIVE".format(widgets.size), Modifier.testTag("widgets_section"))
        Spacer(Modifier.height(d.space4))
        val plan = WidgetGridPlanner.plan(widgets.map { it.id })
        WidgetGridLayout(plan.placements, Modifier.testTag("widget_board")) {
          widgets.forEach { definition -> WidgetCard(definition, clock, onAction) }
        }
      }
    }
  }
}
