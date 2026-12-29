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
// Nothing's official text families: NType 82 Regular for body/readable UI and
// NType 82 Mono for captions/metadata. Display/title styles keep dot-matrix Doto.
val BodyFontFamily = FontFamily(
  Font(R.font.ntype82_regular, FontWeight.Normal),
  Font(R.font.ntype82_regular, FontWeight.Medium),
)
val MetaFontFamily = FontFamily(
  Font(R.font.ntype82_mono, FontWeight.Normal),
  Font(R.font.ntype82_mono, FontWeight.Medium),
)

private fun display(size: Int, line: Int, weight: FontWeight = FontWeight.Bold) = TextStyle(
  fontFamily = DisplayFontFamily,
  fontWeight = weight,
  fontSize = size.sp,
  lineHeight = line.sp,
  letterSpacing = .2.sp,
  color = TextPrimary,
)

object LauncherTextStyles {
  // TV type scale: hierarchy is larger than the web mock for 10-foot viewing,
  // while compact widget internals keep their own small captions.
  val brand = display(32, 36, FontWeight.ExtraBold)
  val toolbarClock = display(28, 34)
  val topTab = display(26, 32)
  val sectionTitle = display(40, 46)
  val panelTitle = display(40, 46)
  val libraryTitle = display(44, 50)
  val mediaTitle = display(30, 36)
  val secondsDisplay = display(76, 68)
  val weatherDisplay = display(72, 65)
  val kanjiDisplay = TextStyle(fontFamily = FontFamily.SansSerif, fontWeight = FontWeight.Bold, fontSize = 64.sp, lineHeight = 64.sp, color = TextPrimary)
  val body = TextStyle(fontFamily = BodyFontFamily, fontWeight = FontWeight.Medium, fontSize = 15.sp, lineHeight = 20.sp, color = TextPrimary)
  val dockLabel = display(15, 18)
  val metadata = TextStyle(fontFamily = MetaFontFamily, fontWeight = FontWeight.Medium, fontSize = 11.sp, lineHeight = 14.sp, color = TextMuted)
}

val SpeedTvTypography = Typography(
  bodyMedium = LauncherTextStyles.body,
  titleLarge = LauncherTextStyles.sectionTitle,
  labelSmall = LauncherTextStyles.metadata,
)
