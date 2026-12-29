package com.speedtv.launcher.ui.overlay

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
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
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.foundation.focusGroup
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.paneTitle
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.speedtv.launcher.R
import com.speedtv.launcher.data.Wallpaper
import com.speedtv.launcher.data.WallpaperId
import com.speedtv.launcher.ui.LauncherAction
import com.speedtv.launcher.ui.components.dottedFocusBorder
import com.speedtv.launcher.ui.focus.FocusId
import com.speedtv.launcher.ui.focus.LocalLauncherFocusedId
import com.speedtv.launcher.ui.focus.launcherFocus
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

@Composable
fun WallpaperPanel(
  wallpapers: List<Wallpaper>,
  selectedId: WallpaperId,
  onAction: (LauncherAction) -> Unit,
  modifier: Modifier = Modifier,
) {
  val d = LocalLauncherDimens.current
  PanelFrame("Wallpaper", "wallpaper_panel", modifier) {
    PanelHeader("PERSONALIZE", "Wallpaper", "Close wallpaper selector", onAction)
    Spacer(Modifier.height(d.space4))
    Column(Modifier.fillMaxWidth().weight(1f).verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(d.space4)) {
      wallpapers.forEach { wallpaper ->
        WallpaperChoice(wallpaper, wallpaper.id == selectedId, onAction)
      }
    }
    Spacer(Modifier.height(d.space3))
    Text("↑ ↓  Choose    BACK  Back", style = LauncherTextStyles.metadata, color = TextSecondary)
  }
}

@Composable
private fun WallpaperChoice(
  wallpaper: Wallpaper,
  selected: Boolean,
  onAction: (LauncherAction) -> Unit,
) {
  val d = LocalLauncherDimens.current
  val id = FocusId.WallpaperChoice(wallpaper.id)
  val focused = LocalLauncherFocusedId.current == id
  Column(
    Modifier
      .fillMaxWidth()
      .clip(RoundedCornerShape(d.controlRadius))
      .background(if (focused) RaisedSurface else PanelSurface)
      .dottedFocusBorder(focused, TextPrimary, d.controlRadius)
      .launcherFocus(id, wallpaper.name, onAction, { onAction(LauncherAction.ChooseWallpaper(wallpaper.id)) })
      .semantics { this.selected = selected }
      .padding(d.space1),
  ) {
    Box(Modifier.fillMaxWidth().aspectRatio(16f / 9f).clip(RoundedCornerShape(d.space2)).background(WidgetSurface)) {
      wallpaper.thumbnailRes?.let {
        Image(painterResource(it), null, Modifier.fillMaxSize(), contentScale = ContentScale.Crop)
      } ?: Text("OFF", style = LauncherTextStyles.sectionTitle, color = TextSecondary, modifier = Modifier.align(Alignment.Center))
    }
    Row(Modifier.fillMaxWidth().padding(horizontal = d.space2, vertical = d.space3), verticalAlignment = Alignment.CenterVertically) {
      Text(wallpaper.name, style = LauncherTextStyles.body, modifier = Modifier.weight(1f), maxLines = 1, overflow = TextOverflow.Ellipsis)
      if (selected) Box(Modifier.size(8.dp * d.scale).clip(CircleShape).background(SpeedRed))
    }
  }
}

@Composable
internal fun PanelFrame(
  title: String,
  tag: String,
  modifier: Modifier,
  content: @Composable androidx.compose.foundation.layout.ColumnScope.() -> Unit,
) {
  val d = LocalLauncherDimens.current
  Column(
    modifier
      .shadow(28.dp * d.scale, RoundedCornerShape(d.panelRadius), clip = false)
      .clip(RoundedCornerShape(d.panelRadius))
      .background(PanelSurface)
      .focusGroup()
      .semantics { paneTitle = title }
      .testTag(tag)
      .padding(d.space6),
    content = content,
  )
}

@Composable
internal fun PanelHeader(
  eyebrow: String,
  title: String,
  closeLabel: String,
  onAction: (LauncherAction) -> Unit,
) {
  val d = LocalLauncherDimens.current
  Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
    Column(Modifier.weight(1f)) {
      Text(eyebrow, style = LauncherTextStyles.metadata, color = TextSecondary)
      Text(title, style = LauncherTextStyles.panelTitle, maxLines = 1)
    }
    val focused = LocalLauncherFocusedId.current == FocusId.PanelClose
    Box(
      Modifier
        .size(d.toolbarButton)
        .clip(RoundedCornerShape(d.controlRadius))
        .background(if (focused) FocusIvory else RaisedSurface)
        .dottedFocusBorder(focused, TextPrimary, d.controlRadius)
        .launcherFocus(FocusId.PanelClose, closeLabel, onAction, { onAction(LauncherAction.CloseOverlay) }),
      contentAlignment = Alignment.Center,
    ) {
      Icon(painterResource(R.drawable.ic_close), null, tint = if (focused) TextInverse else TextPrimary, modifier = Modifier.size(23.dp * d.scale))
    }
  }
}
