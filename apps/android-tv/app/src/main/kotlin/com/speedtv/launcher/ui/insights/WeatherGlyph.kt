package com.speedtv.launcher.ui.insights

import androidx.compose.foundation.Canvas
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.RoundRect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathOperation
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.translate
import com.speedtv.launcher.ui.theme.TextPrimary

/**
 * Monochrome, Nothing-style weather glyph drawn with Canvas (no colourful emoji):
 * stroked sun ring with dot-matrix rays, solid cloud silhouette, line rain, dot snow,
 * bolt thunder and line fog. `isDay = false` swaps clear/partly sun for a crescent moon.
 */
internal enum class WeatherGlyphKind { CLEAR, PARTLY, CLOUD, FOG, RAIN, SNOW, THUNDER }

internal fun weatherGlyphKind(code: Int): WeatherGlyphKind = when (code) {
  0 -> WeatherGlyphKind.CLEAR
  1, 2 -> WeatherGlyphKind.PARTLY
  3 -> WeatherGlyphKind.CLOUD
  45, 48 -> WeatherGlyphKind.FOG
  51, 53, 55, 56, 57, 61, 63, 65, 66, 67, 80, 81, 82 -> WeatherGlyphKind.RAIN
  71, 73, 75, 77, 85, 86 -> WeatherGlyphKind.SNOW
  95, 96, 99 -> WeatherGlyphKind.THUNDER
  else -> WeatherGlyphKind.CLOUD
}

@Composable
fun WeatherGlyph(
  code: Int,
  isDay: Boolean,
  modifier: Modifier = Modifier,
  tint: Color = TextPrimary,
) {
  val kind = weatherGlyphKind(code)
  Canvas(modifier) {
    val u = size.minDimension
    val ox = (size.width - u) / 2f
    val oy = (size.height - u) / 2f
    fun pt(x: Float, y: Float) = Offset(ox + x * u, oy + y * u)
    fun circleRect(center: Offset, radius: Float) = Rect(center.x - radius, center.y - radius, center.x + radius, center.y + radius)
    val strokeW = u * 0.06f
    val lineStroke = Stroke(width = strokeW, cap = StrokeCap.Round)

    fun sun(cx: Float, cy: Float, radius: Float, rays: Boolean = true) {
      drawCircle(tint, radius * u, pt(cx, cy), style = Stroke(width = strokeW))
      if (!rays) return
      val rayInner = radius + 0.085f
      val rayOuter = radius + 0.165f
      for (i in 0 until 8) {
        val angle = Math.toRadians((i * 45).toDouble())
        val dx = kotlin.math.cos(angle).toFloat()
        val dy = kotlin.math.sin(angle).toFloat()
        drawLine(
          tint,
          pt(cx + dx * rayInner, cy + dy * rayInner),
          pt(cx + dx * rayOuter, cy + dy * rayOuter),
          strokeWidth = strokeW * 0.85f,
          cap = StrokeCap.Round,
        )
      }
    }

    fun moon(cx: Float, cy: Float, radius: Float) {
      val disc = Path().apply { addOval(circleRect(pt(cx, cy), radius * u)) }
      val bite = Path().apply { addOval(circleRect(pt(cx + radius * 0.62f, cy - radius * 0.28f), radius * u * 0.86f)) }
      val crescent = Path()
      crescent.op(disc, bite, PathOperation.Difference)
      drawPath(crescent, tint)
    }

    fun cloud(cx: Float, cy: Float, scale: Float) {
      fun c(x: Float, y: Float) = pt(cx + (x - 0.5f) * scale, cy + (y - 0.5f) * scale)
      val body = Path().apply {
        addRoundRect(
          RoundRect(
            rect = Rect(c(0.16f, 0.50f), Size(0.68f * u * scale, 0.26f * u * scale)),
            cornerRadius = CornerRadius(0.13f * u * scale, 0.13f * u * scale),
          ),
        )
      }
      val left = Path().apply { addOval(circleRect(c(0.34f, 0.44f), 0.14f * u * scale)) }
      val top = Path().apply { addOval(circleRect(c(0.52f, 0.34f), 0.19f * u * scale)) }
      val right = Path().apply { addOval(circleRect(c(0.68f, 0.47f), 0.13f * u * scale)) }
      body.op(body, left, PathOperation.Union)
      body.op(body, top, PathOperation.Union)
      body.op(body, right, PathOperation.Union)
      drawPath(body, tint)
    }

    when (kind) {
      WeatherGlyphKind.CLEAR -> if (isDay) {
        sun(0.5f, 0.5f, 0.19f)
      } else {
        moon(0.5f, 0.52f, 0.26f)
      }

      WeatherGlyphKind.PARTLY -> {
        if (isDay) {
          sun(0.34f, 0.35f, 0.115f)
        } else {
          moon(0.33f, 0.35f, 0.16f)
        }
        translate(ox + 0.10f * u, oy + 0.13f * u) {
          // Draw the cloud in normalized canvas coordinates, nudged to the lower right.
          val localU = u
          fun c(cx: Float, cy: Float) = Offset(cx * localU, cy * localU)
          val body = Path().apply {
            addRoundRect(
              RoundRect(
                rect = Rect(c(0.20f, 0.50f), Size(0.62f * localU, 0.25f * localU)),
                cornerRadius = CornerRadius(0.12f * localU, 0.12f * localU),
              ),
            )
          }
          val left = Path().apply { addOval(circleRect(c(0.36f, 0.45f), 0.13f * localU)) }
          val top = Path().apply { addOval(circleRect(c(0.53f, 0.35f), 0.18f * localU)) }
          val right = Path().apply { addOval(circleRect(c(0.68f, 0.48f), 0.12f * localU)) }
          body.op(body, left, PathOperation.Union)
          body.op(body, top, PathOperation.Union)
          body.op(body, right, PathOperation.Union)
          drawPath(body, tint)
        }
      }

      WeatherGlyphKind.CLOUD -> cloud(0.5f, 0.46f, 1f)

      WeatherGlyphKind.FOG -> {
        cloud(0.5f, 0.38f, 0.92f)
        for (i in 0 until 3) {
          val y = 0.74f + i * 0.085f
          val x1 = if (i == 1) 0.24f else 0.18f
          val x2 = if (i == 1) 0.76f else 0.82f
          drawLine(tint, pt(x1, y), pt(x2, y), strokeWidth = strokeW * 0.9f, cap = StrokeCap.Round)
        }
      }

      WeatherGlyphKind.RAIN -> {
        cloud(0.5f, 0.40f, 0.94f)
        for (i in 0 until 3) {
          val x = 0.32f + i * 0.18f
          drawLine(tint, pt(x, 0.72f), pt(x - 0.055f, 0.86f), strokeWidth = strokeW * 0.85f, cap = StrokeCap.Round)
        }
      }

      WeatherGlyphKind.SNOW -> {
        cloud(0.5f, 0.40f, 0.94f)
        for (i in 0 until 3) {
          drawCircle(tint, 0.045f * u, pt(0.32f + i * 0.18f, 0.79f))
        }
      }

      WeatherGlyphKind.THUNDER -> {
        cloud(0.5f, 0.38f, 0.94f)
        val bolt = Path().apply {
          moveTo(0.54f * u, 0.64f * u)
          lineTo(0.42f * u, 0.82f * u)
          lineTo(0.50f * u, 0.82f * u)
          lineTo(0.45f * u, 0.98f * u)
          lineTo(0.62f * u, 0.76f * u)
          lineTo(0.53f * u, 0.76f * u)
          lineTo(0.60f * u, 0.64f * u)
          close()
        }
        translate(ox, oy) { drawPath(bolt, tint) }
      }
    }
  }
}
