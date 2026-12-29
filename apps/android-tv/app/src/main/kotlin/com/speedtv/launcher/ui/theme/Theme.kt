package com.speedtv.launcher.ui.theme

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable

private val SpeedTvColors = darkColorScheme(
  primary = TextPrimary,
  onPrimary = TextInverse,
  secondary = TextSecondary,
  background = Graphite,
  onBackground = TextPrimary,
  surface = WidgetSurface,
  onSurface = TextPrimary,
  surfaceVariant = RaisedSurface,
  onSurfaceVariant = TextSecondary,
  outline = Outline,
  error = SpeedRed,
)

@Composable
fun SpeedTvTheme(content: @Composable () -> Unit) {
  MaterialTheme(colorScheme = SpeedTvColors, typography = SpeedTvTypography, content = content)
}
