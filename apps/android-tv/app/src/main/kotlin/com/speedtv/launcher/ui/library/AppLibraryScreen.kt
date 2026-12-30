package com.speedtv.launcher.ui.library

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.foundation.focusGroup
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.paneTitle
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.speedtv.launcher.R
import com.speedtv.launcher.data.LauncherApp
import com.speedtv.launcher.ui.LauncherAction
import com.speedtv.launcher.ui.components.AppIcon
import com.speedtv.launcher.ui.components.dottedFocusBorder
import com.speedtv.launcher.ui.focus.FocusId
import com.speedtv.launcher.ui.focus.LocalLauncherFocusedId
import com.speedtv.launcher.ui.focus.launcherFocus
import com.speedtv.launcher.ui.theme.FocusIvory
import com.speedtv.launcher.ui.theme.LauncherTextStyles
import com.speedtv.launcher.ui.theme.LibraryBlack
import com.speedtv.launcher.ui.theme.LocalLauncherDimens
import com.speedtv.launcher.ui.theme.RaisedSurface
import com.speedtv.launcher.ui.theme.TextInverse
import com.speedtv.launcher.ui.theme.TextPrimary
import com.speedtv.launcher.ui.theme.TextSecondary

@Composable
fun AppLibraryScreen(
  apps: List<LauncherApp>,
  onAction: (LauncherAction) -> Unit,
  modifier: Modifier = Modifier,
  isStale: Boolean = false,
) {
  val d = LocalLauncherDimens.current
  BoxWithConstraints(
    modifier
      .fillMaxSize()
      // Subtle translucency lets the live wallpaper show through the app grid.
      .background(LibraryBlack.copy(alpha = .86f))
      .focusGroup()
      .semantics { paneTitle = "App library" }
      .testTag("app_library"),
  ) {
    val side = maxWidth * d.contentSideFraction
    Column(Modifier.fillMaxSize().padding(horizontal = side, vertical = d.space6)) {
      Row(Modifier.fillMaxWidth().height(100.dp * d.scale), verticalAlignment = Alignment.CenterVertically) {
        Column {
          Text("APP LIBRARY", style = LauncherTextStyles.metadata, color = TextSecondary)
          Row(verticalAlignment = Alignment.Bottom) {
            Text("All apps", style = LauncherTextStyles.libraryTitle)
            Spacer(Modifier.width(d.space3))
            Text(apps.size.toString(), style = LauncherTextStyles.metadata, modifier = Modifier.padding(bottom = d.space2))
            if (isStale) {
              Spacer(Modifier.width(d.space2))
              Text("STALE", style = LauncherTextStyles.metadata, color = TextSecondary, modifier = Modifier.padding(bottom = d.space2))
            }
          }
        }
        Spacer(Modifier.weight(1f))
        LibraryCloseButton(onAction)
      }
      Spacer(Modifier.height(d.space6))
      Column(Modifier.fillMaxWidth().weight(1f).verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(d.space8)) {
        if (apps.isEmpty()) {
          Text(
            "No apps are currently available",
            style = LauncherTextStyles.body,
            color = TextSecondary,
            modifier = Modifier.testTag("app_library_empty"),
          )
        }
        apps.chunked(6).forEach { rowApps ->
          Row(Modifier.fillMaxWidth().height(100.dp * d.scale), horizontalArrangement = Arrangement.spacedBy(d.space8)) {
            rowApps.forEach { app -> LibraryAppTile(app, onAction, Modifier.weight(1f)) }
            repeat(6 - rowApps.size) { Spacer(Modifier.weight(1f)) }
          }
        }
      }
      Spacer(Modifier.height(d.space4))
      Text("BACK  ·  Back to Home", style = LauncherTextStyles.metadata, color = TextSecondary)
    }
  }
}

@Composable
private fun LibraryCloseButton(onAction: (LauncherAction) -> Unit) {
  val d = LocalLauncherDimens.current
  val focused = LocalLauncherFocusedId.current == FocusId.LibraryClose
  Row(
    Modifier
      .clip(RoundedCornerShape(d.controlRadius))
      .background(if (focused) FocusIvory else RaisedSurface)
      .dottedFocusBorder(focused, TextPrimary, d.controlRadius)
      .launcherFocus(FocusId.LibraryClose, "Close app library", onAction, { onAction(LauncherAction.CloseOverlay) })
      .padding(horizontal = d.space4, vertical = d.space3),
    verticalAlignment = Alignment.CenterVertically,
  ) {
    Icon(painterResource(R.drawable.ic_close), null, tint = if (focused) TextInverse else TextPrimary, modifier = Modifier.size(22.dp * d.scale))
    Spacer(Modifier.width(d.space2))
    Text("Close", style = LauncherTextStyles.body, color = if (focused) TextInverse else TextPrimary)
  }
}

@Composable
private fun LibraryAppTile(
  app: LauncherApp,
  onAction: (LauncherAction) -> Unit,
  modifier: Modifier = Modifier,
) {
  val d = LocalLauncherDimens.current
  val id = FocusId.LibraryApp(app.id)
  val focused = LocalLauncherFocusedId.current == id
  Box(
    modifier
      .height(100.dp * d.scale)
      .dottedFocusBorder(focused, TextPrimary, d.widgetRadius, inset = 1.dp * d.scale)
      .launcherFocus(id, "Open ${app.name}", onAction, { onAction(LauncherAction.ActivateApp(app.id)) })
      .padding(d.space1),
  ) {
    Column(
      Modifier
        .fillMaxSize()
        .clip(RoundedCornerShape(d.widgetRadius))
        .background(if (focused) FocusIvory else RaisedSurface),
      horizontalAlignment = Alignment.CenterHorizontally,
      verticalArrangement = Arrangement.Center,
    ) {
      AppIcon(
        app,
        focused = false,
        modifier = if (app.hasBanner) {
          Modifier.width(98.dp * d.scale).height(55.dp * d.scale)
        } else {
          Modifier.size(58.dp * d.scale)
        },
        onLightSurface = focused,
        showBackground = false,
      )
      Spacer(Modifier.height(d.space2))
      Text(
        app.name,
        style = LauncherTextStyles.body,
        color = if (focused) TextInverse else TextPrimary,
        maxLines = 1,
        overflow = TextOverflow.Ellipsis,
        modifier = Modifier.padding(horizontal = d.space2),
      )
    }
  }
}
