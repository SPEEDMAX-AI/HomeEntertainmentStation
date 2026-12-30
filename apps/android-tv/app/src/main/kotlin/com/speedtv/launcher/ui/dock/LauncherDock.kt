package com.speedtv.launcher.ui.dock

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.foundation.background
import androidx.compose.foundation.border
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
  // Big 16:9 dock tiles with comfortable breathing room: wider gaps and more
  // inner padding make each tile ~116 dp wide, so 119 dp tall keeps the banner
  // artwork proportionate inside the rounded box.
  val tileHeight by animateDpAsState(
    targetValue = 119.dp * d.scale,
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
        .padding(horizontal = d.space4, vertical = d.space3),
      horizontalArrangement = Arrangement.spacedBy(d.space5),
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
  val tileShape = RoundedCornerShape(d.space4)
  Box(
    modifier
      .fillMaxHeight()
      // Inset the tile from the Dock shell so the selection ring and shadow have
      // breathing room.
      .padding(horizontal = 6.dp * d.scale, vertical = 3.dp * d.scale)
      .shadow(if (focused) 12.dp * d.scale else 0.dp, tileShape, clip = false)
      .clip(tileShape)
      // Nothing-style selection: keep the dark artwork tile and mark focus with
      // a dot-matrix outline (real circular dots) plus the red accent dot.
      .background(Color.Transparent)
      .dottedFocusBorder(
        visible = focused,
        color = FocusIvory,
        cornerRadius = d.space4,
        dotDiameter = 4.dp * d.scale,
        centerGap = 5.dp * d.scale,
        inset = 2.dp * d.scale,
      )
      .launcherFocus(id, label, onAction, onClick),
  ) {
    // Artwork-only tile: the wide banner (or centred square icon fallback) fills
    // the existing rounded tile wrapper; no separate app-name label.
    AppIcon(
      app,
      focused = false,
      modifier = Modifier.align(Alignment.Center).fillMaxSize(),
      onLightSurface = false,
      showBackground = false,
    )
    if (focused) {
      Box(
        Modifier.align(Alignment.BottomCenter).padding(bottom = 5.dp * d.scale)
          .size(6.dp * d.scale).clip(CircleShape).background(SpeedRed),
      )
    }
  }
}
