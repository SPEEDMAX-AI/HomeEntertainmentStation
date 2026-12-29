package com.speedtv.launcher.ui.home.widgets

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.speedtv.launcher.R
import com.speedtv.launcher.ui.theme.DisplayFontFamily
import com.speedtv.launcher.ui.theme.LauncherTextStyles
import com.speedtv.launcher.ui.theme.LocalLauncherDimens
import com.speedtv.launcher.ui.theme.SpeedRed
import com.speedtv.launcher.ui.theme.TextPrimary

@Composable
fun WidgetGalleryCard(modifier: Modifier = Modifier) {
  val d = LocalLauncherDimens.current
  val images = listOf(
    R.drawable.artwork_interstellar,
    R.drawable.artwork_last_of_us,
    R.drawable.artwork_batman,
    R.drawable.artwork_hdmi_game,
  )
  Box(modifier.fillMaxSize()) {
    Column(Modifier.fillMaxSize(), verticalArrangement = androidx.compose.foundation.layout.Arrangement.spacedBy(2.dp * d.scale)) {
      for (row in 0 until 2) {
        Row(Modifier.fillMaxWidth().weight(1f), horizontalArrangement = androidx.compose.foundation.layout.Arrangement.spacedBy(2.dp * d.scale)) {
          for (column in 0 until 2) {
            Image(
              painterResource(images[row * 2 + column]),
              contentDescription = null,
              modifier = Modifier.weight(1f).fillMaxSize(),
              contentScale = ContentScale.Crop,
            )
          }
        }
      }
    }
    Box(Modifier.fillMaxSize().background(Brush.verticalGradient(listOf(Color.Transparent, Color.Transparent, Color.Black.copy(alpha = .88f)))))
    Row(Modifier.align(Alignment.BottomStart).fillMaxWidth().padding(22.dp * d.scale), verticalAlignment = Alignment.Bottom) {
      Column(Modifier.weight(1f)) {
        Text("Photo gallery", color = TextPrimary, fontFamily = DisplayFontFamily, fontWeight = FontWeight.Bold, fontSize = 25.sp)
        Text("4 photos · 2 × 2", style = LauncherTextStyles.metadata)
      }
      Box(Modifier.size(8.dp * d.scale).clip(CircleShape).background(SpeedRed))
    }
  }
}
