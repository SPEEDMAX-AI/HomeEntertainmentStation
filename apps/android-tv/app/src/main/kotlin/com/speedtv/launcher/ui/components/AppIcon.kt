package com.speedtv.launcher.ui.components

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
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
import android.content.ComponentName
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
  val installedBanner = remember(app.hasBanner, app.packageName, app.activityName) {
    if (!app.hasBanner || app.packageName == null) {
      null
    } else {
      runCatching {
        val pm = context.packageManager
        val pkg = app.packageName
        val activityBanner = app.activityName?.let { name ->
          runCatching { pm.getActivityBanner(ComponentName(pkg, name)) }.getOrNull()
        }
        val drawable = activityBanner ?: pm.getApplicationBanner(pkg)
        drawable?.let { d ->
          val w = d.intrinsicWidth.takeIf { it > 0 } ?: 320
          val h = d.intrinsicHeight.takeIf { it > 0 } ?: 180
          // TV banners are wide (16:9); reject square artwork here so the square
          // icon path below handles it instead of stretching it.
          if (w <= h * 1.25f) return@let null
          val targetH = 180
          val targetW = (targetH.toFloat() * w / h).toInt().coerceIn(160, 640)
          d.toBitmap(targetW, targetH).asImageBitmap()
        }
      }.getOrNull()
    }
  }
  val installedIcon = remember(app.packageName, installedBanner) {
    if (installedBanner != null) return@remember null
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
    if (installedBanner != null) {
      // Wide TV banner (Google Play / Leanback style) on a dark chip so
      // transparent light logos stay visible on the focused ivory tile.
      Box(
        Modifier.fillMaxSize().clip(RoundedCornerShape(8.dp * dimens.scale)).background(Color(0xFF101214)),
        contentAlignment = Alignment.Center,
      ) {
        Image(
          bitmap = installedBanner,
          contentDescription = null,
          contentScale = ContentScale.Fit,
          modifier = Modifier.fillMaxSize().padding(2.dp * dimens.scale),
        )
      }
    } else if (installedIcon != null) {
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
