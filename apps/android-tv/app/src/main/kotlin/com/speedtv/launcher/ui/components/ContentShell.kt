package com.speedtv.launcher.ui.components

import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Density
import com.speedtv.launcher.ui.theme.LauncherDimens
import com.speedtv.launcher.ui.theme.LocalLauncherDimens

/**
 * TV composition calibration. The web mock was authored on a 1920-unit desktop
 * canvas; Android TV's 10-foot UI needs larger rows, icons and type. Mapping
 * the reference canvas to 1422 x 800 design units enlarges the complete
 * composition by 1.35x while 5% overscan margins stay percentage-based.
 */
internal const val TvDesignScale = 1.35f
internal const val TvTextScaleMultiplier = 1.0f

@Composable
fun ContentShell(
  modifier: Modifier = Modifier,
  content: @Composable () -> Unit,
) {
  BoxWithConstraints(modifier.fillMaxSize()) {
    // A unit-less design scale keeps proportions identical on 1080p and 4K panels,
    // whether Android reports 1920x1080dp, 2880x1620dp, or another density bucket.
    val scale = minOf(
      maxWidth.value / (1920f / TvDesignScale),
      maxHeight.value / (1080f / TvDesignScale),
    ).coerceAtLeast(.01f)
    val density = LocalDensity.current
    // Spatial/token scaling keeps compact cards identical on 1080p and 4K.
    // TV hierarchy (brand, tabs, section/media/panel titles, dock labels) is
    // calibrated through LauncherTextStyles tokens rather than a global text
    // multiplier, which would clip dense gallery/calendar/weather cards.
    CompositionLocalProvider(
      LocalLauncherDimens provides LauncherDimens(scale),
      LocalDensity provides Density(density.density, density.fontScale * scale * TvTextScaleMultiplier),
    ) {
      content()
    }
  }
}
