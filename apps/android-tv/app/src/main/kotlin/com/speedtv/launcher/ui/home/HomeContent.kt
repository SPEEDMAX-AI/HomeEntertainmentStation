package com.speedtv.launcher.ui.home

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
import com.speedtv.launcher.data.WidgetDefinition
import com.speedtv.launcher.ui.LauncherAction
import com.speedtv.launcher.ui.components.SectionHeading
import com.speedtv.launcher.ui.home.widgets.WidgetCard
import com.speedtv.launcher.ui.home.widgets.WidgetGridLayout
import com.speedtv.launcher.ui.home.widgets.WidgetGridPlanner
import com.speedtv.launcher.ui.theme.LocalLauncherDimens

/**
 * Home shows only the wallpaper and enabled widgets. TV inputs and media rows
 * live on the Continue Watching tab.
 */
@Composable
fun HomeContent(
  widgets: List<WidgetDefinition>,
  clock: ClockSnapshot?,
  onAction: (LauncherAction) -> Unit,
  modifier: Modifier = Modifier,
) {
  if (widgets.isEmpty()) return
  val d = LocalLauncherDimens.current
  Column(
    modifier
      .verticalScroll(rememberScrollState())
      .padding(top = d.focusClearance, bottom = d.space4)
      .testTag("home_content"),
  ) {
    SectionHeading("Widgets", "%02d ACTIVE".format(widgets.size), Modifier.testTag("widgets_section"))
    Spacer(Modifier.height(d.space4))
    val plan = WidgetGridPlanner.plan(widgets.map { it.id })
    WidgetGridLayout(plan.placements, Modifier.fillMaxWidth().testTag("widget_board")) {
      widgets.forEach { definition -> WidgetCard(definition, clock, onAction) }
    }
  }
}
