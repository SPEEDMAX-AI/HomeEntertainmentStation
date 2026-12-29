package com.speedtv.launcher.ui.components

import android.provider.Settings
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.RoundRect
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathMeasure
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import com.speedtv.launcher.ui.theme.LocalLauncherDimens

/** Draws one rounded path sampled into actual circular dots (never a second solid ring). */
@Composable
fun Modifier.dottedFocusBorder(
  visible: Boolean,
  color: Color,
  cornerRadius: Dp,
  dotDiameter: Dp = 2.5.dp * LocalLauncherDimens.current.scale,
  centerGap: Dp = 5.dp * LocalLauncherDimens.current.scale,
  inset: Dp = 2.dp * LocalLauncherDimens.current.scale,
): Modifier = drawWithCache {
  if (!visible || size.width <= 0f || size.height <= 0f) {
    onDrawWithContent { drawContent() }
  } else {
    val insetPx = inset.toPx().coerceAtMost(minOf(size.width, size.height) / 4f)
    val radiusPx = cornerRadius.toPx()
    val dotRadius = dotDiameter.toPx() / 2f
    val step = (dotDiameter + centerGap).toPx().coerceAtLeast(1f)
    val path = Path().apply {
      addRoundRect(
        RoundRect(
          left = insetPx,
          top = insetPx,
          right = size.width - insetPx,
          bottom = size.height - insetPx,
          cornerRadius = CornerRadius(radiusPx, radiusPx),
        ),
      )
    }
    val measure = PathMeasure().apply { setPath(path, false) }
    val points = buildList {
      var distance = 0f
      while (distance < measure.length) {
        add(measure.getPosition(distance))
        distance += step
      }
    }
    onDrawWithContent {
      drawContent()
      points.forEach { point -> drawCircle(color = color, radius = dotRadius, center = point) }
    }
  }
}

@Composable
fun rememberReducedMotion(): Boolean {
  val context = LocalContext.current
  return remember(context) {
    Settings.Global.getFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f) == 0f
  }
}
