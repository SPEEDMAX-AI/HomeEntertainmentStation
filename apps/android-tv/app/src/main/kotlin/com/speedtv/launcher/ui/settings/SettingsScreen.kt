package com.speedtv.launcher.ui.settings

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.compose.LocalLifecycleOwner
import com.speedtv.launcher.data.Wallpaper
import com.speedtv.launcher.data.WallpaperId
import com.speedtv.launcher.data.WidgetDefinition
import com.speedtv.launcher.ui.LayoutSaveStatus
import com.speedtv.launcher.ui.LauncherAction
import com.speedtv.launcher.ui.LauncherUiState
import com.speedtv.launcher.ui.SystemSettingsTarget
import com.speedtv.launcher.ui.WidgetLayoutSaveUi
import com.speedtv.launcher.ui.components.dottedFocusBorder
import com.speedtv.launcher.ui.focus.FocusId
import com.speedtv.launcher.ui.focus.LocalLauncherFocusedId
import com.speedtv.launcher.ui.focus.SettingsActionId
import com.speedtv.launcher.ui.focus.SettingsIntegrationId
import com.speedtv.launcher.ui.focus.SettingsSection
import com.speedtv.launcher.ui.focus.launcherFocus
import com.speedtv.launcher.ui.overlay.PanelFrame
import com.speedtv.launcher.ui.overlay.PanelHeader
import com.speedtv.launcher.ui.theme.FocusIvory
import com.speedtv.launcher.ui.theme.LauncherTextStyles
import com.speedtv.launcher.ui.theme.LocalLauncherDimens
import com.speedtv.launcher.ui.theme.PanelSurface
import com.speedtv.launcher.ui.theme.RaisedSurface
import com.speedtv.launcher.ui.theme.SpeedRed
import com.speedtv.launcher.ui.theme.TextInverse
import com.speedtv.launcher.ui.theme.TextPrimary
import com.speedtv.launcher.ui.theme.TextSecondary
import com.speedtv.launcher.ui.theme.WidgetSurface

private const val SettingsMoveHint = "MOVING Â· â†‘ â†“ REORDER Â· ENTER DROP Â· BACK CANCEL"

/**
 * Centralized in-launcher Settings hub: Wallpaper, Widgets, Health & Permissions
 * and Integrations. Opened by the toolbar Widgets/Wallpaper/Settings buttons on
 * the matching section; Back returns focus to the invoking toolbar button.
 */
@Composable
fun SettingsScreen(
  state: LauncherUiState,
  section: SettingsSection,
  onAction: (LauncherAction) -> Unit,
  modifier: Modifier = Modifier,
) {
  val d = LocalLauncherDimens.current
  PanelFrame("Settings", "settings_panel", modifier) {
    PanelHeader("SPEED TV", "Settings", "Close settings", onAction)
    Spacer(Modifier.height(d.space4))
    SettingsSectionTabs(section, onAction)
    Spacer(Modifier.height(d.space4))
    Box(Modifier.fillMaxWidth().weight(1f)) {
      when (section) {
        SettingsSection.WALLPAPER -> WallpaperSection(state.wallpaperId, onAction)
        SettingsSection.WIDGETS -> WidgetsSection(state, onAction)
        SettingsSection.HEALTH -> HealthSection(onAction)
        SettingsSection.INTEGRATIONS -> IntegrationsSection(onAction)
      }
    }
    Spacer(Modifier.height(d.space3))
    Text(
      "â† â†’  Section    â†‘ â†“  Move    OK  Select    BACK  Close",
      style = LauncherTextStyles.metadata,
      color = TextSecondary,
    )
  }
}

@Composable
private fun SettingsSectionTabs(
  selected: SettingsSection,
  onAction: (LauncherAction) -> Unit,
) {
  val d = LocalLauncherDimens.current
  Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(d.space2)) {
    SettingsSection.entries.forEach { section ->
      val id = FocusId.SettingsTab(section)
      val focused = LocalLauncherFocusedId.current == id
      val isSelected = section == selected
      Box(
        Modifier
          .weight(1f)
          .clip(RoundedCornerShape(d.controlRadius))
          .background(
            when {
              focused -> FocusIvory
              isSelected -> RaisedSurface
              else -> WidgetSurface
            },
          )
          .dottedFocusBorder(focused, TextInverse, d.controlRadius, inset = 2.dp * d.scale)
          .launcherFocus(
            id = id,
            label = section.title,
            onAction = onAction,
            onClick = { onAction(LauncherAction.SelectSettingsSection(section)) },
            role = Role.Tab,
          )
          .semantics { this.selected = isSelected }
          .padding(horizontal = d.space2, vertical = d.space3),
        contentAlignment = Alignment.Center,
      ) {
        Text(
          section.title,
          style = LauncherTextStyles.body,
          color = when {
            focused -> TextInverse
            isSelected -> TextPrimary
            else -> TextSecondary
          },
          fontWeight = if (isSelected) FontWeight.Bold else FontWeight.Medium,
          maxLines = 1,
          overflow = TextOverflow.Ellipsis,
        )
      }
    }
  }
}

@Composable
private fun SectionLabel(text: String) {
  val d = LocalLauncherDimens.current
  Text(
    text,
    style = LauncherTextStyles.metadata,
    color = TextSecondary,
    fontWeight = FontWeight.Bold,
    modifier = Modifier.padding(vertical = d.space1),
  )
}

@Composable
private fun WallpaperSection(
  selectedId: WallpaperId,
  onAction: (LauncherAction) -> Unit,
) {
  val d = LocalLauncherDimens.current
  Column(
    Modifier.fillMaxSize().verticalScroll(rememberScrollState()),
    verticalArrangement = Arrangement.spacedBy(d.space3),
  ) {
    SectionLabel("HOME WALLPAPER")
    com.speedtv.launcher.data.LauncherCatalog.wallpapers.forEach { wallpaper ->
      SettingsWallpaperChoice(wallpaper, wallpaper.id == selectedId, onAction)
    }
  }
}

@Composable
private fun SettingsWallpaperChoice(
  wallpaper: Wallpaper,
  selected: Boolean,
  onAction: (LauncherAction) -> Unit,
) {
  val d = LocalLauncherDimens.current
  val id = FocusId.WallpaperChoice(wallpaper.id)
  val focused = LocalLauncherFocusedId.current == id
  Row(
    Modifier
      .fillMaxWidth()
      .clip(RoundedCornerShape(d.controlRadius))
      .background(
        when {
          focused -> FocusIvory
          selected -> RaisedSurface
          else -> PanelSurface
        },
      )
      .dottedFocusBorder(focused, TextInverse, d.controlRadius, inset = 2.dp * d.scale)
      .launcherFocus(
        id = id,
        label = wallpaper.name,
        onAction = onAction,
        onClick = { onAction(LauncherAction.ChooseWallpaper(wallpaper.id)) },
      )
      .semantics { this.selected = selected }
      .padding(d.space2),
    verticalAlignment = Alignment.CenterVertically,
  ) {
    Box(
      Modifier
        .width(150.dp * d.scale)
        .aspectRatio(16f / 9f)
        .clip(RoundedCornerShape(d.space2))
        .background(WidgetSurface),
    ) {
      wallpaper.thumbnailRes?.let {
        Image(painterResource(it), null, Modifier.fillMaxSize(), contentScale = ContentScale.Crop)
      } ?: Text(
        "OFF",
        style = LauncherTextStyles.metadata,
        color = if (focused) TextInverse else TextSecondary,
        modifier = Modifier.align(Alignment.Center),
      )
    }
    Spacer(Modifier.width(d.space4))
    Text(
      wallpaper.name,
      style = LauncherTextStyles.body,
      color = if (focused) TextInverse else TextPrimary,
      modifier = Modifier.weight(1f),
      maxLines = 2,
      overflow = TextOverflow.Ellipsis,
    )
    if (selected) {
      Spacer(Modifier.width(d.space2))
      Box(
        Modifier
          .size(8.dp * d.scale)
          .clip(CircleShape)
          .background(if (focused) TextInverse else SpeedRed),
      )
    }
  }
}

private sealed interface WidgetSectionEntry {
  data class Heading(val text: String, val tag: String) : WidgetSectionEntry
  data object Gap : WidgetSectionEntry
  data class Row(
    val definition: WidgetDefinition,
    val enabled: Boolean,
    val canReorder: Boolean,
    val moving: Boolean,
  ) : WidgetSectionEntry
}

@Composable
private fun WidgetsSection(
  state: LauncherUiState,
  onAction: (LauncherAction) -> Unit,
) {
  val d = LocalLauncherDimens.current
  val definitions = state.content.widgets
  val enabledIds = state.enabledWidgetIds
  val enabled = enabledIds.mapNotNull { id -> definitions.firstOrNull { it.id == id } }
  val available = definitions.filterNot { it.id in enabledIds }
  val capabilities = state.widgetLayoutCapabilities
  val move = state.widgetMove
  Column(Modifier.fillMaxSize()) {
    Column(
      Modifier.fillMaxWidth().weight(1f).verticalScroll(rememberScrollState()),
      verticalArrangement = Arrangement.spacedBy(d.space2),
    ) {
      // One stable call site lets Compose move keyed rows between the enabled
      // and available groups without recreating the focused focus target.
      val rows: List<WidgetSectionEntry> = buildList {
        add(WidgetSectionEntry.Heading("ON HOME Â· ${enabled.size}", "widget_enabled_section"))
        enabled.forEach { definition ->
          add(
            WidgetSectionEntry.Row(
              definition = definition,
              enabled = true,
              canReorder = capabilities.canReorder,
              moving = move?.draggedId == definition.id,
            ),
          )
        }
        add(WidgetSectionEntry.Gap)
        add(WidgetSectionEntry.Heading("AVAILABLE Â· ${available.size}", "widget_available_section"))
        available.forEach { definition ->
          add(WidgetSectionEntry.Row(definition, enabled = false, canReorder = false, moving = false))
        }
      }
      rows.forEach { entry ->
        when (entry) {
          is WidgetSectionEntry.Heading -> WidgetGroupHeading(entry.text, entry.tag)
          WidgetSectionEntry.Gap -> Spacer(Modifier.height(d.space2))
          is WidgetSectionEntry.Row -> key(entry.definition.id) {
            SettingsWidgetChoiceRow(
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
    WidgetLayoutSaveStatus(state.widgetLayoutSave, onAction)
    Text(
      if (move != null) {
        SettingsMoveHint
      } else if (capabilities.canReorder) {
        "â†‘ â†“  Choose    ENTER  Add / remove    RIGHT / HOLD ENTER  Reorder"
      } else {
        "â†‘ â†“  Choose    ENTER  Add / remove"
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
private fun WidgetLayoutSaveStatus(
  layoutSave: WidgetLayoutSaveUi,
  onAction: (LauncherAction) -> Unit,
) {
  val d = LocalLauncherDimens.current
  val text = when (layoutSave.status) {
    LayoutSaveStatus.IDLE -> return
    LayoutSaveStatus.SAVING -> "Saving"
    LayoutSaveStatus.SAVED -> "Saved"
    LayoutSaveStatus.ERROR -> "Error Â· Retry"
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
        } else {
          Modifier
        },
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
private fun SettingsWidgetChoiceRow(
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
    moving -> "${definition.name}. $SettingsMoveHint"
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
        .background(
          when {
            focused -> FocusIvory
            enabled -> RaisedSurface
            else -> RaisedSurface
          },
        )
        .dottedFocusBorder(focused, TextInverse, d.controlRadius, inset = 2.dp * d.scale)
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
        .padding(horizontal = d.space4, vertical = d.space3),
      verticalAlignment = Alignment.CenterVertically,
    ) {
      Column(Modifier.weight(1f)) {
        Text(
          definition.name,
          style = LauncherTextStyles.body,
          color = if (focused) TextInverse else TextPrimary,
          maxLines = 1,
          overflow = TextOverflow.Ellipsis,
        )
        Text(
          if (moving) SettingsMoveHint else definition.detail,
          style = LauncherTextStyles.metadata,
          color = when {
            focused -> TextInverse.copy(alpha = .72f)
            moving -> TextPrimary
            else -> TextSecondary
          },
          maxLines = if (moving) 2 else 1,
          overflow = TextOverflow.Ellipsis,
        )
      }
      Spacer(Modifier.width(d.space2))
      Text(
        action,
        style = LauncherTextStyles.metadata,
        color = when {
          focused -> if (moving) SpeedRed else TextInverse
          moving -> TextPrimary
          enabled -> TextPrimary
          else -> SpeedRed
        },
        fontWeight = FontWeight.Bold,
      )
    }
  }
}

@Composable
private fun HealthSection(onAction: (LauncherAction) -> Unit) {
  val d = LocalLauncherDimens.current
  val context = LocalContext.current
  val lifecycleOwner = LocalLifecycleOwner.current
  var refresh by remember { mutableIntStateOf(0) }
  DisposableEffect(lifecycleOwner) {
    val observer = LifecycleEventObserver { _, event ->
      if (event == Lifecycle.Event.ON_RESUME) refresh += 1
    }
    lifecycleOwner.lifecycle.addObserver(observer)
    onDispose { lifecycleOwner.lifecycle.removeObserver(observer) }
  }
  val health = remember(context, refresh) { SettingsHealthInspector.inspect(context) }
  Column(
    Modifier.fillMaxSize().verticalScroll(rememberScrollState()),
    verticalArrangement = Arrangement.spacedBy(d.space2),
  ) {
    SectionLabel("HEALTH & PERMISSIONS")
    HealthStatusRow(
      label = "Home redirect service",
      hint = "Returns to Speed TV when the stock Home appears",
      active = health.homeRedirectActive,
      tag = "settings_health_home_redirect",
    )
    HealthStatusRow(
      label = "TV listings",
      hint = "READ_TV_LISTINGS for Watch Next previews",
      active = health.tvListingsGranted,
      tag = "settings_health_tv_listings",
    )
    HealthStatusRow(
      label = "Usage access",
      hint = "PACKAGE_USAGE_STATS for recent app ordering",
      active = health.usageAccessGranted,
      tag = "settings_health_usage_access",
    )
    HealthStatusRow(
      label = "Notification listener",
      hint = "Now playing from media notifications",
      active = health.notificationListenerEnabled,
      tag = "settings_health_notification_listener",
    )
    HealthStatusRow(
      label = "Device Owner",
      hint = "Dedicated-device HOME and lock task policy",
      active = health.deviceOwner,
      tag = "settings_health_device_owner",
    )
    Spacer(Modifier.height(d.space3))
    SectionLabel("SYSTEM SETTINGS")
    SettingsActionId.entries.forEach { actionId ->
      SettingsActionRow(actionId, actionHint(actionId), onAction)
    }
  }
}

@Composable
private fun HealthStatusRow(
  label: String,
  hint: String,
  active: Boolean,
  tag: String,
) {
  val d = LocalLauncherDimens.current
  Row(
    Modifier
      .fillMaxWidth()
      .clip(RoundedCornerShape(d.controlRadius))
      .background(WidgetSurface)
      .testTag(tag)
      .padding(horizontal = d.space4, vertical = d.space3),
    verticalAlignment = Alignment.CenterVertically,
  ) {
    Column(Modifier.weight(1f)) {
      Text(label, style = LauncherTextStyles.body, color = TextPrimary, maxLines = 1, overflow = TextOverflow.Ellipsis)
      Text(hint, style = LauncherTextStyles.metadata, color = TextSecondary, maxLines = 2, overflow = TextOverflow.Ellipsis)
    }
    Spacer(Modifier.width(d.space3))
    Row(verticalAlignment = Alignment.CenterVertically) {
      Box(
        Modifier
          .size(8.dp * d.scale)
          .clip(CircleShape)
          .background(if (active) FocusIvory else SpeedRed),
      )
      Spacer(Modifier.width(d.space2))
      Text(
        if (active) "Active" else "Off",
        style = LauncherTextStyles.metadata,
        color = if (active) TextPrimary else SpeedRed,
        fontWeight = FontWeight.Bold,
      )
    }
  }
}

@Composable
private fun SettingsActionRow(
  actionId: SettingsActionId,
  hint: String,
  onAction: (LauncherAction) -> Unit,
) {
  val d = LocalLauncherDimens.current
  val id = FocusId.SettingsAction(actionId)
  val focused = LocalLauncherFocusedId.current == id
  Row(
    Modifier
      .fillMaxWidth()
      .clip(RoundedCornerShape(d.controlRadius))
      .background(if (focused) FocusIvory else RaisedSurface)
      .dottedFocusBorder(focused, TextInverse, d.controlRadius, inset = 2.dp * d.scale)
      .launcherFocus(
        id = id,
        label = actionId.title,
        onAction = onAction,
        onClick = { onAction(LauncherAction.OpenSystemSettings(actionId.toSystemTarget())) },
      )
      .padding(horizontal = d.space4, vertical = d.space3),
    verticalAlignment = Alignment.CenterVertically,
  ) {
    Column(Modifier.weight(1f)) {
      Text(
        actionId.title,
        style = LauncherTextStyles.body,
        color = if (focused) TextInverse else TextPrimary,
        maxLines = 1,
        overflow = TextOverflow.Ellipsis,
      )
      Text(
        hint,
        style = LauncherTextStyles.metadata,
        color = if (focused) TextInverse.copy(alpha = .72f) else TextSecondary,
        maxLines = 1,
        overflow = TextOverflow.Ellipsis,
      )
    }
    Spacer(Modifier.width(d.space2))
    Text(
      "â€º",
      style = LauncherTextStyles.body,
      color = if (focused) TextInverse else TextSecondary,
    )
  }
}

@Composable
private fun IntegrationsSection(onAction: (LauncherAction) -> Unit) {
  val d = LocalLauncherDimens.current
  Column(
    Modifier.fillMaxSize().verticalScroll(rememberScrollState()),
    verticalArrangement = Arrangement.spacedBy(d.space2),
  ) {
    SectionLabel("INTEGRATIONS")
    Text(
      "Connect external services. Setup arrives in a later update.",
      style = LauncherTextStyles.metadata,
      color = TextSecondary,
    )
    Spacer(Modifier.height(d.space1))
    SettingsIntegrationId.entries.forEach { integrationId ->
      val id = FocusId.SettingsIntegration(integrationId)
      val focused = LocalLauncherFocusedId.current == id
      Row(
        Modifier
          .fillMaxWidth()
          .clip(RoundedCornerShape(d.controlRadius))
          .background(if (focused) FocusIvory else RaisedSurface)
          .dottedFocusBorder(focused, TextInverse, d.controlRadius, inset = 2.dp * d.scale)
          .launcherFocus(
            id = id,
            label = "${integrationId.title}. Coming soon",
            onAction = onAction,
            onClick = { onAction(LauncherAction.OpenIntegration(integrationId)) },
          )
          .padding(horizontal = d.space4, vertical = d.space3),
        verticalAlignment = Alignment.CenterVertically,
      ) {
        Column(Modifier.weight(1f)) {
          Text(
            integrationId.title,
            style = LauncherTextStyles.body,
            color = if (focused) TextInverse else TextPrimary,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
          )
          Text(
            "${integrationId.detail} Â· Not configured",
            style = LauncherTextStyles.metadata,
            color = if (focused) TextInverse.copy(alpha = .72f) else TextSecondary,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
          )
        }
        Spacer(Modifier.width(d.space2))
        Text(
          "COMING SOON",
          style = LauncherTextStyles.metadata,
          color = if (focused) TextInverse else TextSecondary,
          fontWeight = FontWeight.Bold,
        )
      }
    }
  }
}

private fun actionHint(id: SettingsActionId): String = when (id) {
  SettingsActionId.SYSTEM -> "Open Android TV settings"
  SettingsActionId.NETWORK -> "Wi-Fi and network preferences"
  SettingsActionId.ACCESSIBILITY -> "Enable the Speed TV home redirect service"
  SettingsActionId.USAGE_ACCESS -> "Grant usage access for recent apps"
}

private fun SettingsActionId.toSystemTarget(): SystemSettingsTarget = when (this) {
  SettingsActionId.SYSTEM -> SystemSettingsTarget.SYSTEM
  SettingsActionId.NETWORK -> SystemSettingsTarget.NETWORK
  SettingsActionId.ACCESSIBILITY -> SystemSettingsTarget.ACCESSIBILITY
  SettingsActionId.USAGE_ACCESS -> SystemSettingsTarget.USAGE_ACCESS
}
