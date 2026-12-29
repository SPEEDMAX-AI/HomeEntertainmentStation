package com.speedtv.launcher.ui.theme

import androidx.compose.runtime.Immutable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/**
 * Reference tokens. ContentShell scales this value object and font density (never the scene
 * bitmap) from the actual 16:9 viewport, so 1080p and 4K retain the same proportions.
 */
@Immutable
data class LauncherDimens(val scale: Float = 1f) {
  val space1: Dp get() = 4.dp * scale
  val space2: Dp get() = 8.dp * scale
  val space3: Dp get() = 12.dp * scale
  val space4: Dp get() = 16.dp * scale
  val space5: Dp get() = 20.dp * scale
  val space6: Dp get() = 24.dp * scale
  val space8: Dp get() = 32.dp * scale
  /** Google TV overscan-safe side margin (5% of 960dp = 48dp). */
  val contentSideFraction: Float get() = .05f
  val widgetRow: Dp get() = 188.dp * scale
  val widgetHorizontalGap: Dp get() = 18.dp * scale
  val widgetVerticalGap: Dp get() = 20.dp * scale
  val widgetRadius: Dp get() = 18.dp * scale
  val mediaRadius: Dp get() = 22.dp * scale
  val panelRadius: Dp get() = 14.dp * scale
  val controlRadius: Dp get() = 12.dp * scale
  val appIconBox: Dp get() = 72.dp * scale
  val toolbarButton: Dp get() = 56.dp * scale
  val focusClearance: Dp get() = 8.dp * scale
  val panelWidth: Dp get() = 346.dp * scale
  val holdDownThreshold: Long get() = 450L
  val toastDuration: Long get() = 2200L
}

val LocalLauncherDimens = staticCompositionLocalOf { LauncherDimens() }
