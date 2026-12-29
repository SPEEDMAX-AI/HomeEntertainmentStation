package com.speedtv.launcher.ui.overlay

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import com.speedtv.launcher.data.WidgetDefinition
import com.speedtv.launcher.data.WidgetId
import com.speedtv.launcher.ui.LauncherAction
import com.speedtv.launcher.ui.components.dottedFocusBorder
import com.speedtv.launcher.ui.focus.FocusId
import com.speedtv.launcher.ui.focus.LocalLauncherFocusedId
import com.speedtv.launcher.ui.focus.launcherFocus
import com.speedtv.launcher.ui.theme.LauncherTextStyles
import com.speedtv.launcher.ui.theme.LocalLauncherDimens
import com.speedtv.launcher.ui.theme.RaisedSurface
import com.speedtv.launcher.ui.theme.SpeedRed
import com.speedtv.launcher.ui.theme.TextPrimary
import com.speedtv.launcher.ui.theme.TextSecondary

@Composable
fun WidgetPanel(
  definitions: List<WidgetDefinition>,
  enabledIds: List<WidgetId>,
  onAction: (LauncherAction) -> Unit,
  modifier: Modifier = Modifier,
) {
  val d = LocalLauncherDimens.current
  PanelFrame("Widgets", "widget_panel", modifier) {
    PanelHeader("HOME SCREEN", "Widgets", "Close widget picker", onAction)
    Spacer(Modifier.height(d.space4))
    Column(Modifier.fillMaxWidth().weight(1f).verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(d.space2)) {
      definitions.forEach { definition ->
        WidgetChoiceRow(definition, definition.id in enabledIds, onAction)
      }
    }
    Spacer(Modifier.height(d.space3))
    Text("↑ ↓  Choose    ENTER  Add / remove", style = LauncherTextStyles.metadata, color = TextSecondary, maxLines = 1)
  }
}

@Composable
private fun WidgetChoiceRow(
  definition: WidgetDefinition,
  enabled: Boolean,
  onAction: (LauncherAction) -> Unit,
) {
  val d = LocalLauncherDimens.current
  val id = FocusId.WidgetChoice(definition.id)
  val focused = LocalLauncherFocusedId.current == id
  val action = if (enabled) "REMOVE" else "ADD"
  Row(
    Modifier
      .fillMaxWidth()
      .clip(RoundedCornerShape(d.controlRadius))
      .background(if (focused || enabled) RaisedSurface else RaisedSurface.copy(alpha = .55f))
      .dottedFocusBorder(focused, TextPrimary, d.controlRadius)
      .launcherFocus(id, "$action ${definition.name}. ${definition.detail}", onAction, { onAction(LauncherAction.ToggleWidget(definition.id)) })
      .semantics { selected = enabled }
      .padding(horizontal = d.space4, vertical = d.space4),
    verticalAlignment = Alignment.CenterVertically,
  ) {
    Column(Modifier.weight(1f)) {
      Text(definition.name, style = LauncherTextStyles.body, maxLines = 1, overflow = TextOverflow.Ellipsis)
      Text(definition.detail, style = LauncherTextStyles.metadata, maxLines = 1, overflow = TextOverflow.Ellipsis)
    }
    Spacer(Modifier.height(d.space2))
    Text(action, style = LauncherTextStyles.metadata, color = if (enabled) TextPrimary else SpeedRed, fontWeight = FontWeight.Bold)
  }
}
