package com.speedtv.launcher.ui.overlay

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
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
import androidx.compose.runtime.key
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.speedtv.launcher.data.WidgetDefinition
import com.speedtv.launcher.data.WidgetId
import com.speedtv.launcher.runtime.domain.WidgetLayoutCapabilities
import com.speedtv.launcher.ui.LayoutSaveStatus
import com.speedtv.launcher.ui.LauncherAction
import com.speedtv.launcher.ui.WidgetLayoutSaveUi
import com.speedtv.launcher.ui.WidgetMoveSession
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

private const val MoveHint = "MOVING · ↑ ↓ REORDER · ENTER DROP · BACK CANCEL"

private sealed interface PanelEntry {
  data class Heading(val text: String, val tag: String) : PanelEntry
  data object Gap : PanelEntry
  data class Row(val definition: WidgetDefinition, val enabled: Boolean, val canReorder: Boolean, val moving: Boolean) : PanelEntry
}

@Composable
fun WidgetPanel(
  definitions: List<WidgetDefinition>,
  enabledIds: List<WidgetId>,
  onAction: (LauncherAction) -> Unit,
  modifier: Modifier = Modifier,
  capabilities: WidgetLayoutCapabilities = WidgetLayoutCapabilities(canReorder = false),
  move: WidgetMoveSession? = null,
  layoutSave: WidgetLayoutSaveUi = WidgetLayoutSaveUi(LayoutSaveStatus.IDLE),
) {
  val d = LocalLauncherDimens.current
  val enabled = enabledIds.mapNotNull { id -> definitions.firstOrNull { it.id == id } }
  val available = definitions.filterNot { it.id in enabledIds }
  PanelFrame("Widgets", "widget_panel", modifier) {
    PanelHeader("HOME SCREEN", "Widgets", "Close widget picker", onAction)
    Spacer(Modifier.height(d.space4))
    Column(
      Modifier.fillMaxWidth().weight(1f).verticalScroll(rememberScrollState()),
      verticalArrangement = Arrangement.spacedBy(d.space2),
    ) {
      // One stable call site lets Compose move keyed rows between the enabled
      // and available groups without recreating the focused focus target.
      val rows: List<PanelEntry> = buildList {
        add(PanelEntry.Heading("ON HOME · ${enabled.size}", "widget_enabled_section"))
        enabled.forEach { definition ->
          add(PanelEntry.Row(definition, enabled = true, canReorder = capabilities.canReorder, moving = move?.draggedId == definition.id))
        }
        add(PanelEntry.Gap)
        add(PanelEntry.Heading("AVAILABLE · ${available.size}", "widget_available_section"))
        available.forEach { definition ->
          add(PanelEntry.Row(definition, enabled = false, canReorder = false, moving = false))
        }
      }
      rows.forEach { entry ->
        when (entry) {
          is PanelEntry.Heading -> WidgetGroupHeading(entry.text, entry.tag)
          PanelEntry.Gap -> Spacer(Modifier.height(d.space2))
          is PanelEntry.Row -> key(entry.definition.id) {
            WidgetChoiceRow(
              definition = entry.definition,
              enabled = entry.enabled,
              canReorder = entry.canReorder,
              moving = entry.moving,
              onAction = onAction,
            )
          }
        }
      }
    }
    Spacer(Modifier.height(d.space3))
    LayoutSaveStatus(layoutSave, onAction)
    Text(
      if (move != null) MoveHint else if (capabilities.canReorder) {
        "↑ ↓  Choose    ENTER  Add / remove    RIGHT / HOLD ENTER  Reorder"
      } else {
        "↑ ↓  Choose    ENTER  Add / remove"
      },
      style = LauncherTextStyles.metadata,
      color = TextSecondary,
      maxLines = 2,
      modifier = Modifier.then(if (move != null) Modifier.testTag("widget_move_hint") else Modifier),
    )
  }
}

@Composable
private fun WidgetGroupHeading(text: String, tag: String) {
  Text(
    text,
    style = LauncherTextStyles.metadata,
    color = TextSecondary,
    fontWeight = FontWeight.Bold,
    modifier = Modifier.padding(vertical = LocalLauncherDimens.current.space1).testTag(tag),
  )
}

@Composable
private fun LayoutSaveStatus(
  layoutSave: WidgetLayoutSaveUi,
  onAction: (LauncherAction) -> Unit,
) {
  val d = LocalLauncherDimens.current
  val text = when (layoutSave.status) {
    LayoutSaveStatus.IDLE -> return
    LayoutSaveStatus.SAVING -> "Saving"
    LayoutSaveStatus.SAVED -> "Saved"
    LayoutSaveStatus.ERROR -> "Error · Retry"
  }
  Text(
    text,
    style = LauncherTextStyles.metadata,
    color = if (layoutSave.status == LayoutSaveStatus.ERROR) SpeedRed else TextSecondary,
    modifier = Modifier
      .padding(bottom = d.space2)
      .testTag("widget_layout_save")
      .then(
        if (layoutSave.status == LayoutSaveStatus.ERROR) {
          Modifier.clickable { onAction(LauncherAction.RetryWidgetLayoutSave) }
        } else Modifier,
      )
      .semantics {
        if (layoutSave.status == LayoutSaveStatus.ERROR) role = Role.Button
        contentDescription = if (layoutSave.status == LayoutSaveStatus.ERROR) {
          "Widget layout save error. Activate to retry."
        } else {
          "Widget layout $text"
        }
      },
  )
}

@Composable
private fun WidgetChoiceRow(
  definition: WidgetDefinition,
  enabled: Boolean,
  canReorder: Boolean,
  moving: Boolean,
  onAction: (LauncherAction) -> Unit,
) {
  val d = LocalLauncherDimens.current
  val id = FocusId.WidgetChoice(definition.id)
  val focused = LocalLauncherFocusedId.current == id
  val action = if (moving) "MOVING" else if (enabled) "REMOVE" else "ADD"
  val tagId = definition.id.storageKey.removePrefix("widget-").replace('-', '_')
  val moveTag = when {
    moving -> "widget_move_active_$tagId"
    enabled -> "widget_move_enabled_$tagId"
    else -> null
  }
  val label = when {
    moving -> "${definition.name}. $MoveHint"
    enabled && canReorder -> "REMOVE ${definition.name}. ${definition.detail}. Right or hold Enter to reorder."
    else -> "$action ${definition.name}. ${definition.detail}"
  }
  val shape = RoundedCornerShape(d.controlRadius)
  Box(
    Modifier
      .fillMaxWidth()
      .then(if (moveTag != null) Modifier.testTag(moveTag) else Modifier),
  ) {
    Row(
      Modifier
        .fillMaxWidth()
        .graphicsLayer {
          if (moving) {
            translationY = -4.dp.toPx()
            scaleX = 1.015f
            scaleY = 1.015f
          }
        }
        .shadow(if (moving) 14.dp * d.scale else 0.dp, shape, clip = false)
        .clip(shape)
        .background(if (focused || enabled) RaisedSurface else RaisedSurface.copy(alpha = .55f))
        .dottedFocusBorder(focused, TextPrimary, d.controlRadius)
        .launcherFocus(
          id = id,
          label = label,
          onAction = onAction,
          onClick = {
            onAction(LauncherAction.RequestPanelFocus(id))
            onAction(if (moving) LauncherAction.DropWidget else LauncherAction.ToggleWidget(definition.id))
          },
        )
        .semantics { selected = enabled }
        .padding(horizontal = d.space4, vertical = d.space4),
      verticalAlignment = Alignment.CenterVertically,
    ) {
      Column(Modifier.weight(1f)) {
        Text(definition.name, style = LauncherTextStyles.body, maxLines = 1, overflow = TextOverflow.Ellipsis)
        Text(
          if (moving) MoveHint else definition.detail,
          style = LauncherTextStyles.metadata,
          color = if (moving) TextPrimary else TextSecondary,
          maxLines = if (moving) 2 else 1,
          overflow = TextOverflow.Ellipsis,
        )
      }
      Spacer(Modifier.height(d.space2))
      Text(
        action,
        style = LauncherTextStyles.metadata,
        color = if (enabled) TextPrimary else SpeedRed,
        fontWeight = FontWeight.Bold,
      )
    }
  }
}
