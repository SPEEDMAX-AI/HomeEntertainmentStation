package com.speedtv.launcher.ui.dock

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.speedtv.launcher.data.LauncherApp
import com.speedtv.launcher.data.LauncherCatalog
import com.speedtv.launcher.ui.LauncherAction
import com.speedtv.launcher.ui.components.AppIcon
import com.speedtv.launcher.ui.components.dottedFocusBorder
import com.speedtv.launcher.ui.components.rememberReducedMotion
import com.speedtv.launcher.ui.focus.FocusId
import com.speedtv.launcher.ui.focus.LocalLauncherFocusedId
import com.speedtv.launcher.ui.focus.launcherFocus
import com.speedtv.launcher.ui.theme.DockSurface
import com.speedtv.launcher.ui.theme.FocusIvory
import com.speedtv.launcher.ui.theme.LauncherTextStyles
import com.speedtv.launcher.ui.theme.LocalLauncherDimens
import com.speedtv.launcher.ui.theme.SpeedRed
import com.speedtv.launcher.ui.theme.TextInverse
import com.speedtv.launcher.ui.theme.TextPrimary

@Composable
fun LauncherDock(
  apps: List<LauncherApp>,
  expanded: Boolean,
  onAction: (LauncherAction) -> Unit,
  modifier: Modifier = Modifier,
) {
  val d = LocalLauncherDimens.current
  val reducedMotion = rememberReducedMotion()
  val tileHeight by animateDpAsState(
    targetValue = (if (expanded) 108 else 72).dp * d.scale,
    animationSpec = tween(if (reducedMotion) 0 else 180),
    label = "dockExpansion",
  )
  // Height follows the animated expanded/collapsed tile height so the Dock sits
  // flush against the bottom screen edge with no reserved empty band above it.
  Box(modifier.fillMaxWidth().height(tileHeight).testTag("dock"), contentAlignment = Alignment.BottomCenter) {
    Row(
      Modifier
        .fillMaxSize()
        .shadow(16.dp * d.scale, RoundedCornerShape(d.space6), clip = false)
        .clip(RoundedCornerShape(d.space6))
        .background(DockSurface.copy(alpha = .97f))
        .padding(horizontal = d.space2, vertical = d.space1),
      horizontalArrangement = Arrangement.spacedBy(d.space8),
    ) {
      apps.forEach { app ->
        DockTile(app, FocusId.DockApp(app.id), expanded, onAction, Modifier.weight(1f)) {
          onAction(LauncherAction.ActivateApp(app.id))
        }
      }
      DockTile(LauncherCatalog.appLibrary, FocusId.DockLibrary, expanded, onAction, Modifier.weight(1f)) {
        onAction(LauncherAction.OpenAppLibrary)
      }
    }
  }
}

@Composable
private fun DockTile(
  app: LauncherApp,
  id: FocusId,
  expanded: Boolean,
  onAction: (LauncherAction) -> Unit,
  modifier: Modifier = Modifier,
  onClick: () -> Unit,
) {
  val d = LocalLauncherDimens.current
  val focused = LocalLauncherFocusedId.current == id
  val label = if (id == FocusId.DockLibrary) "Open app library" else "Open ${app.name}"
  Box(
    modifier
      .fillMaxHeight()
      // Inset the focus tile from the Dock shell so its white surface, dotted
      // border and shadow have comfortable breathing room.
      .padding(horizontal = 6.dp * d.scale, vertical = 3.dp * d.scale)
      .shadow(if (focused) 12.dp * d.scale else 0.dp, RoundedCornerShape(d.space4), clip = false)
      .clip(RoundedCornerShape(d.space4))
      .background(if (focused) FocusIvory else Color.Transparent)
      .dottedFocusBorder(focused, if (focused) TextInverse else TextPrimary, d.space4, inset = 1.dp * d.scale)
      .launcherFocus(id, label, onAction, onClick),
  ) {
    Column(
      Modifier
        .align(Alignment.Center)
        .fillMaxWidth()
        .fillMaxHeight()
        // Reserve a clear lane at the bottom for the red selection dot so it
        // never touches the label text.
        .padding(top = 2.dp * d.scale, bottom = if (expanded) 14.dp * d.scale else 6.dp * d.scale),
      horizontalAlignment = Alignment.CenterHorizontally,
      verticalArrangement = Arrangement.Center,
    ) {
      AppIcon(
        app,
        focused = false,
        modifier = if (app.hasBanner) {
          Modifier.width(82.dp * d.scale).height(46.dp * d.scale)
        } else {
          Modifier.size((if (expanded) 58 else 54).dp * d.scale)
        },
        onLightSurface = focused,
        showBackground = false,
      )
      if (expanded) {
        Spacer(Modifier.height(d.space1))
        AnimatedVisibility(visible = expanded, enter = fadeIn(), exit = fadeOut()) {
          Text(
            app.name,
            style = LauncherTextStyles.dockLabel,
            color = if (focused) TextInverse else TextPrimary,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            textAlign = TextAlign.Center,
            modifier = Modifier.fillMaxWidth().padding(horizontal = 2.dp * d.scale),
          )
        }
      }
    }
    if (focused) {
      Box(Modifier.align(Alignment.BottomCenter).padding(bottom = 6.dp * d.scale).size(5.dp * d.scale).clip(CircleShape).background(SpeedRed))
    }
  }
}
