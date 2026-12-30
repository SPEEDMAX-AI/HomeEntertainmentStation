package com.speedtv.launcher.ui.toolbar

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.focusGroup
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInParent
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import com.speedtv.launcher.R
import com.speedtv.launcher.clock.ClockSnapshot
import com.speedtv.launcher.data.HomeTab
import com.speedtv.launcher.runtime.domain.providers.NowPlaying
import com.speedtv.launcher.ui.LauncherAction
import com.speedtv.launcher.ui.components.dottedFocusBorder
import com.speedtv.launcher.ui.components.rememberReducedMotion
import com.speedtv.launcher.ui.focus.FocusId
import com.speedtv.launcher.ui.focus.LocalLauncherFocusedId
import com.speedtv.launcher.ui.focus.tabFocusId
import com.speedtv.launcher.ui.focus.SettingsSection
import com.speedtv.launcher.ui.focus.launcherFocus
import com.speedtv.launcher.ui.theme.FocusIvory
import com.speedtv.launcher.ui.theme.LauncherTextStyles
import com.speedtv.launcher.ui.theme.LocalLauncherDimens
import com.speedtv.launcher.ui.theme.Outline
import com.speedtv.launcher.ui.theme.SpeedRed
import com.speedtv.launcher.ui.theme.TextInverse
import com.speedtv.launcher.ui.theme.TextMuted
import com.speedtv.launcher.ui.theme.TextPrimary
import com.speedtv.launcher.ui.theme.TextSecondary

@Composable
fun LauncherToolbar(
  selectedTab: HomeTab,
  clock: ClockSnapshot?,
  onAction: (LauncherAction) -> Unit,
  modifier: Modifier = Modifier,
  nowPlaying: NowPlaying? = null,
  networkConnected: Boolean = true,
  wifiConnected: Boolean = false,
  wifiSignalLevel: Int = 0,
  wifiRssiDbm: Int? = null,
  onToolbarFocusChanged: (Boolean) -> Unit = {},
) {
  val d = LocalLauncherDimens.current
  val tabScroll = rememberScrollState()
  val tabRanges = remember { mutableStateMapOf<FocusId, IntRange>() }
  val density = LocalDensity.current
  // Smooth, deterministic strip scrolling: keep the selected tab comfortably
  // inside the fixed-width strip with a margin from both edges.
  LaunchedEffect(selectedTab, tabRanges.size, tabScroll.maxValue) {
    val range = tabRanges[selectedTab.tabFocusId()] ?: return@LaunchedEffect
    val viewport = tabScroll.viewportSize
    if (viewport <= 0) return@LaunchedEffect
    val margin = with(density) { 14.dp.toPx() }.toInt()
    val target = when {
      range.first < tabScroll.value + margin -> range.first - margin
      range.last > tabScroll.value + viewport - margin -> range.last - viewport + margin
      else -> return@LaunchedEffect
    }
    tabScroll.animateScrollTo(target.coerceIn(0, tabScroll.maxValue))
  }
  Row(
    modifier
      .height(100.dp * d.scale)
      .focusGroup()
      .onFocusChanged { onToolbarFocusChanged(it.hasFocus) },
    verticalAlignment = Alignment.CenterVertically,
  ) {
    Row(verticalAlignment = Alignment.CenterVertically) {
      Image(
        painter = painterResource(R.drawable.logo_avatar),
        contentDescription = "Speed",
        contentScale = ContentScale.Crop,
        modifier = Modifier.size(48.dp * d.scale).clip(CircleShape),
      )
      Spacer(Modifier.width(d.space3))
      Text("Speed", style = LauncherTextStyles.brand, maxLines = 1)
      Spacer(Modifier.width(d.space4))
      Box(Modifier.width(1.dp * d.scale).height(38.dp * d.scale).background(Color.White.copy(alpha = .16f)))
    }
    // Fixed-width tab strip: it takes only the space between the brand and the
    // clock/toolbar buttons. Extra tabs scroll horizontally and the focused tab
    // is brought into view by launcherFocus's BringIntoViewRequester, so titles
    // can never run into the time or icons.
    Row(
      Modifier
        .weight(1f)
        .padding(start = d.space3, end = d.space8)
        .horizontalScroll(tabScroll),
      verticalAlignment = Alignment.CenterVertically,
      horizontalArrangement = Arrangement.spacedBy(d.space3),
    ) {
      MeasuredTopTab(FocusId.TabHome, HomeTab.HOME, "Home", selectedTab == HomeTab.HOME, onAction) { tabRanges[FocusId.TabHome] = it }
      MeasuredTopTab(FocusId.TabWatching, HomeTab.CONTINUE_WATCHING, "Watching", selectedTab == HomeTab.CONTINUE_WATCHING, onAction) { tabRanges[FocusId.TabWatching] = it }
      MeasuredTopTab(FocusId.TabGallery, HomeTab.GALLERY, "Gallery", selectedTab == HomeTab.GALLERY, onAction) { tabRanges[FocusId.TabGallery] = it }
      MeasuredTopTab(FocusId.TabIptv, HomeTab.IPTV, "IPTV", selectedTab == HomeTab.IPTV, onAction) { tabRanges[FocusId.TabIptv] = it }
      MeasuredTopTab(FocusId.TabGaming, HomeTab.GAMING, "Gaming", selectedTab == HomeTab.GAMING, onAction) { tabRanges[FocusId.TabGaming] = it }
      MeasuredTopTab(FocusId.TabInsights, HomeTab.INSIGHTS, "Insights", selectedTab == HomeTab.INSIGHTS, onAction) { tabRanges[FocusId.TabInsights] = it }
    }
    nowPlaying?.let { playing ->
      Text(
        "${if (playing.isPlaying) "▶" else "Ⅱ"} ${playing.title}${playing.artist?.let { " · $it" }.orEmpty()}",
        style = LauncherTextStyles.body,
        color = TextSecondary,
        maxLines = 1,
        overflow = androidx.compose.ui.text.style.TextOverflow.Ellipsis,
        modifier = Modifier.width(240.dp * d.scale).testTag("now_playing_toolbar"),
      )
      Spacer(Modifier.width(d.space4))
    }
    // Extra breathing room between the scrolling tab strip and the clock.
    Spacer(Modifier.width(d.space4))
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(d.space2)) {
      Text(clock?.time ?: "--:--", style = LauncherTextStyles.toolbarClock)
      Spacer(Modifier.width(d.space2))
      ToolbarButton(FocusId.ToolbarSearch, "Google search", R.drawable.ic_search, onAction) { onAction(LauncherAction.OpenSearch) }
      ToolbarButton(FocusId.ToolbarWidgets, "Widget settings", R.drawable.ic_widgets, onAction) {
        onAction(LauncherAction.OpenSettingsPanel(SettingsSection.WIDGETS, FocusId.ToolbarWidgets))
      }
      ToolbarButton(FocusId.ToolbarWallpaper, "Wallpaper settings", R.drawable.ic_wallpaper, onAction) {
        onAction(LauncherAction.OpenSettingsPanel(SettingsSection.WALLPAPER, FocusId.ToolbarWallpaper))
      }
      WifiToolbarButton(
        connected = wifiConnected,
        level = wifiSignalLevel,
        rssiDbm = wifiRssiDbm,
        onAction = onAction,
      )
      ToolbarButton(FocusId.ToolbarSettings, "Settings", R.drawable.ic_settings, onAction) {
        onAction(LauncherAction.OpenSettingsPanel(SettingsSection.HEALTH, FocusId.ToolbarSettings))
      }
    }
  }
}

@Composable
private fun MeasuredTopTab(
  id: FocusId,
  tab: HomeTab,
  label: String,
  selected: Boolean,
  onAction: (LauncherAction) -> Unit,
  onMeasured: (IntRange) -> Unit,
) {
  Box(
    Modifier.onGloballyPositioned { coordinates ->
      val x = coordinates.positionInParent().x.toInt()
      onMeasured(x..(x + coordinates.size.width))
    },
  ) {
    TopTab(id, tab, label, selected, onAction)
  }
}

@Composable
private fun TopTab(
  id: FocusId,
  tab: HomeTab,
  label: String,
  selected: Boolean,
  onAction: (LauncherAction) -> Unit,
) {
  val d = LocalLauncherDimens.current
  val focused = LocalLauncherFocusedId.current == id
  val reducedMotion = rememberReducedMotion()
  val scale by animateFloatAsState(if (focused && !reducedMotion) 1.04f else 1f, tween(if (reducedMotion) 0 else 150), label = "tabScale")
  Box(
    Modifier
      .graphicsLayer { scaleX = scale; scaleY = scale }
      .clip(RoundedCornerShape(d.controlRadius))
      .background(if (focused) Color.White.copy(alpha = .08f) else Color.Transparent)
      .dottedFocusBorder(focused, TextPrimary, d.controlRadius, inset = 1.dp * d.scale)
      .launcherFocus(
        id = id,
        label = label,
        onAction = onAction,
        role = Role.Tab,
        onClick = { onAction(LauncherAction.SelectTab(tab, true)) },
        bringIntoViewOnFocus = false,
      )
      .semantics { this.selected = selected }
      // Roomy tab hit/focus area: the dotted selection outline wraps generous padding on
      // both sides of the title, so only ~3-4 tabs show at once and the strip scrolls.
      .padding(horizontal = d.space5, vertical = d.space3),
  ) {
    Text(label, style = LauncherTextStyles.topTab, color = if (selected) TextPrimary else TextSecondary, maxLines = 1)
    if (selected) {
      Box(Modifier.align(Alignment.BottomCenter).padding(top = 31.dp * d.scale).size(5.dp * d.scale).clip(CircleShape).background(SpeedRed))
    }
  }
}

/**
 * Real Wi-Fi hardware indicator: 4 signal bars lit according to the current RSSI, or dim bars
 * plus a red dot when not connected. Focusable like the other toolbar buttons; OK/tap opens
 * the system Wi-Fi settings screen.
 */
@Composable
private fun WifiToolbarButton(
  connected: Boolean,
  level: Int,
  rssiDbm: Int?,
  onAction: (LauncherAction) -> Unit,
) {
  val d = LocalLauncherDimens.current
  val focused = LocalLauncherFocusedId.current == FocusId.ToolbarWifi
  val reducedMotion = rememberReducedMotion()
  val scale by animateFloatAsState(if (focused && !reducedMotion) 1.08f else 1f, tween(if (reducedMotion) 0 else 150), label = "wifiScale")
  val bars = if (connected) level.coerceIn(1, 4) else 0
  val label = if (connected) {
    "Wi-Fi settings · connected · $bars of 4 bars" + (rssiDbm?.let { " · $it dBm" } ?: "")
  } else {
    "Wi-Fi settings · not connected"
  }
  val litColor = when {
    focused -> TextInverse
    connected -> TextPrimary
    else -> TextMuted.copy(alpha = .45f)
  }
  val unlitColor = if (focused) TextInverse.copy(alpha = .25f) else Outline
  Box(
    Modifier
      .size(d.toolbarButton)
      .graphicsLayer { scaleX = scale; scaleY = scale }
      .clip(RoundedCornerShape(d.controlRadius))
      .background(if (focused) FocusIvory else Color.Black.copy(alpha = .2f))
      .dottedFocusBorder(focused, TextInverse, d.controlRadius, inset = 2.dp * d.scale)
      .launcherFocus(
        id = FocusId.ToolbarWifi,
        label = label,
        onAction = onAction,
        role = Role.Button,
        onClick = { onAction(LauncherAction.OpenSystemSettings(com.speedtv.launcher.ui.SystemSettingsTarget.NETWORK)) },
      )
      .testTag("wifi_status"),
    contentAlignment = Alignment.Center,
  ) {
    Row(
      verticalAlignment = Alignment.Bottom,
      horizontalArrangement = Arrangement.spacedBy(3.dp * d.scale),
    ) {
      for (index in 0 until 4) {
        val barHeight = (7 + index * 5).dp * d.scale
        Box(
          Modifier
            .width(4.dp * d.scale)
            .height(barHeight)
            .clip(RoundedCornerShape(1.5.dp * d.scale))
            .background(if (index < bars) litColor else unlitColor),
        )
      }
    }
    if (!connected) {
      Box(
        Modifier.align(Alignment.TopEnd).padding(10.dp * d.scale).size(9.dp * d.scale).clip(CircleShape).background(SpeedRed),
      )
    }
  }
}

@Composable
private fun ToolbarButton(
  id: FocusId,
  label: String,
  icon: Int,
  onAction: (LauncherAction) -> Unit,
  onClick: () -> Unit,
) {
  val d = LocalLauncherDimens.current
  val focused = LocalLauncherFocusedId.current == id
  val reducedMotion = rememberReducedMotion()
  val scale by animateFloatAsState(if (focused && !reducedMotion) 1.08f else 1f, tween(if (reducedMotion) 0 else 150), label = "buttonScale")
  Box(
    Modifier
      .size(d.toolbarButton)
      .graphicsLayer { scaleX = scale; scaleY = scale }
      .clip(RoundedCornerShape(d.controlRadius))
      .background(if (focused) FocusIvory else Color.Black.copy(alpha = .2f))
      .dottedFocusBorder(focused, TextInverse, d.controlRadius, inset = 2.dp * d.scale)
      .launcherFocus(id, label, onAction, onClick),
    contentAlignment = Alignment.Center,
  ) {
    Icon(painterResource(icon), null, tint = if (focused) TextInverse else TextPrimary, modifier = Modifier.size(28.dp * d.scale))
  }
}
