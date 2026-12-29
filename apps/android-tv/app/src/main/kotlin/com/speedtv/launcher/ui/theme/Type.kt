package com.speedtv.launcher.ui.theme

import androidx.compose.material3.Typography
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.sp
import com.speedtv.launcher.R

val DisplayFontFamily = FontFamily(
  Font(R.font.doto_medium, FontWeight.Medium),
  Font(R.font.doto_bold, FontWeight.Bold),
  Font(R.font.doto_bold, FontWeight.ExtraBold),
)
val BodyFontFamily = FontFamily.SansSerif
val MetaFontFamily = FontFamily.Monospace

private fun display(size: Int, line: Int, weight: FontWeight = FontWeight.Bold) = TextStyle(
  fontFamily = DisplayFontFamily,
  fontWeight = weight,
  fontSize = size.sp,
  lineHeight = line.sp,
  letterSpacing = .2.sp,
  color = TextPrimary,
)

object LauncherTextStyles {
  val brand = display(30, 34, FontWeight.ExtraBold)
  val toolbarClock = display(25, 30)
  val topTab = display(22, 28)
  val sectionTitle = display(30, 36)
  val panelTitle = display(32, 38)
  val libraryTitle = display(36, 42)
  val mediaTitle = display(25, 30)
  val secondsDisplay = display(76, 68)
  val weatherDisplay = display(72, 65)
  val kanjiDisplay = TextStyle(fontFamily = FontFamily.SansSerif, fontWeight = FontWeight.Bold, fontSize = 64.sp, lineHeight = 64.sp, color = TextPrimary)
  val body = TextStyle(fontFamily = BodyFontFamily, fontWeight = FontWeight.Medium, fontSize = 15.sp, lineHeight = 20.sp, color = TextPrimary)
  val dockLabel = display(12, 14)
  val metadata = TextStyle(fontFamily = MetaFontFamily, fontWeight = FontWeight.Medium, fontSize = 11.sp, lineHeight = 14.sp, color = TextMuted)
}

val SpeedTvTypography = Typography(
  bodyMedium = LauncherTextStyles.body,
  titleLarge = LauncherTextStyles.sectionTitle,
  labelSmall = LauncherTextStyles.metadata,
)
