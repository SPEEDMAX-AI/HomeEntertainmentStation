package com.speedtv.launcher.ui.components

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.core.graphics.drawable.toBitmap
import com.speedtv.launcher.R
import com.speedtv.launcher.runtime.domain.model.AppIconModel
import com.speedtv.launcher.runtime.domain.model.Brand
import com.speedtv.launcher.runtime.domain.model.LauncherApp
import com.speedtv.launcher.ui.theme.DisplayFontFamily
import com.speedtv.launcher.ui.theme.FocusIvory
import com.speedtv.launcher.ui.theme.LocalLauncherDimens
import com.speedtv.launcher.ui.theme.RaisedSurface
import com.speedtv.launcher.ui.theme.TextInverse

@Composable
fun AppIcon(
  app: LauncherApp,
  focused: Boolean,
  modifier: Modifier = Modifier,
  onLightSurface: Boolean = false,
  showBackground: Boolean = true,
) {
  val dimens = LocalLauncherDimens.current
  val context = LocalContext.current
  val installedIcon = remember(app.packageName) {
    app.packageName?.let { pkg ->
      runCatching {
        context.packageManager.getApplicationIcon(pkg).toBitmap(96, 96).asImageBitmap()
      }.getOrNull()
    }
  }
  val brand = if (onLightSurface) TextInverse else Color(app.brandColorArgb)
  val background = if (onLightSurface || focused) FocusIvory else RaisedSurface
  Box(
    modifier = modifier
      .size(dimens.appIconBox)
      .then(
        if (showBackground) {
          Modifier.clip(RoundedCornerShape(dimens.space4)).background(background)
        } else Modifier,
      ),
    contentAlignment = Alignment.Center,
  ) {
    if (installedIcon != null) {
      Image(
        bitmap = installedIcon,
        contentDescription = null,
        contentScale = ContentScale.Fit,
        modifier = Modifier
          .size(54.dp * dimens.scale)
          .clip(RoundedCornerShape(12.dp * dimens.scale)),
      )
    } else when (val model = app.icon) {
      is AppIconModel.Resource -> Icon(
        painter = painterResource(model.resId),
        contentDescription = null,
        tint = brand,
        modifier = Modifier.size(34.dp * dimens.scale),
      )
      is AppIconModel.BrandMark -> when (model.brand) {
        Brand.NETFLIX -> BrandText("N", 42, brand, FontWeight.ExtraBold)
        Brand.PRIME -> BrandText("prime", 17, brand, FontWeight.Bold)
        Brand.PLEX -> BrandText("PLEX", 18, brand, FontWeight.ExtraBold)
        Brand.DISNEY -> BrandText("Disney+", 15, brand, FontWeight.Bold)
        Brand.YOUTUBE -> Box(
          Modifier.size(50.dp * dimens.scale, 35.dp * dimens.scale)
            .clip(RoundedCornerShape(9.dp * dimens.scale)).background(brand),
          contentAlignment = Alignment.Center,
        ) {
          Icon(painterResource(R.drawable.ic_play), null, tint = Color.White, modifier = Modifier.size(22.dp * dimens.scale))
        }
        Brand.SPOTIFY -> Box(
          Modifier.size(48.dp * dimens.scale).clip(CircleShape).background(brand),
          contentAlignment = Alignment.Center,
        ) { Text("≋", color = TextInverse, fontSize = 35.sp, fontWeight = FontWeight.Black) }
      }
    }
  }
}

@Composable
private fun BrandText(text: String, size: Int, color: Color, weight: FontWeight) {
  Text(text = text, color = color, fontFamily = DisplayFontFamily, fontWeight = weight, fontSize = size.sp, maxLines = 1)
}
