package com.speedtv.launcher.ui.components

import android.graphics.BitmapFactory
import android.net.Uri
import android.util.LruCache
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.runtime.produceState
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.net.URL
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.platform.LocalContext
import androidx.core.graphics.drawable.toBitmap
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.TransformOrigin
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.speedtv.launcher.R
import com.speedtv.launcher.data.InputSource
import com.speedtv.launcher.data.MediaItem
import com.speedtv.launcher.ui.LauncherAction
import com.speedtv.launcher.ui.focus.FocusId
import com.speedtv.launcher.ui.focus.LocalLauncherFocusedId
import com.speedtv.launcher.ui.focus.launcherFocus
import com.speedtv.launcher.ui.theme.DisplayFontFamily
import com.speedtv.launcher.ui.theme.LauncherTextStyles
import com.speedtv.launcher.ui.theme.LocalLauncherDimens
import com.speedtv.launcher.ui.theme.SpeedRed
import com.speedtv.launcher.ui.theme.TextInverse
import com.speedtv.launcher.ui.theme.TextMuted
import com.speedtv.launcher.ui.theme.TextPrimary
import com.speedtv.launcher.ui.theme.TextSecondary
import com.speedtv.launcher.ui.theme.WidgetSurface

private object CardArtworkCache {
  // Cards are at most ~440 px wide on a 1080p TV; downsampled bitmaps keep the
  // cache small and avoid decoding multi-megapixel posters during horizontal scroll.
  const val MAX_EDGE = 640
  val images = LruCache<String, ImageBitmap>(16)
}

private fun decodeSampledArtwork(bytes: ByteArray): android.graphics.Bitmap? {
  val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
  BitmapFactory.decodeByteArray(bytes, 0, bytes.size, bounds)
  if (bounds.outWidth <= 0 || bounds.outHeight <= 0) return null
  var sample = 1
  while (bounds.outWidth / sample > CardArtworkCache.MAX_EDGE ||
    bounds.outHeight / sample > CardArtworkCache.MAX_EDGE
  ) {
    sample *= 2
  }
  val options = BitmapFactory.Options().apply {
    inSampleSize = sample
    inPreferredConfig = android.graphics.Bitmap.Config.RGB_565
  }
  return BitmapFactory.decodeByteArray(bytes, 0, bytes.size, options)
}

/** Loads TvProvider poster art from content/file/resource or http(s) URIs off the main thread. */
@Composable
private fun rememberCardArtwork(uri: String?): ImageBitmap? {
  val context = LocalContext.current
  val artwork by produceState<ImageBitmap?>(
    initialValue = uri?.let { CardArtworkCache.images.get(it) },
    key1 = uri,
  ) {
    if (uri.isNullOrBlank()) {
      value = null
      return@produceState
    }
    CardArtworkCache.images.get(uri)?.let {
      value = it
      return@produceState
    }
    value = withContext(Dispatchers.IO) {
      runCatching {
        val bytes = if (uri.startsWith("http://", true) || uri.startsWith("https://", true)) {
          val connection = URL(uri).openConnection().apply {
            connectTimeout = 4_000
            readTimeout = 4_000
            setRequestProperty("User-Agent", "SpeedTV/1.0")
          }
          connection.getInputStream().use { it.readBytes() }
        } else {
          context.contentResolver.openInputStream(Uri.parse(uri))?.use { it.readBytes() }
        }
        bytes?.let(::decodeSampledArtwork)?.asImageBitmap()?.also { CardArtworkCache.images.put(uri, it) }
      }.getOrNull()
    }
  }
  return artwork
}

@Composable
fun SectionHeading(title: String, meta: String, modifier: Modifier = Modifier) {
  val d = LocalLauncherDimens.current
  Row(modifier.fillMaxWidth(), verticalAlignment = Alignment.Bottom) {
    Text(title, style = LauncherTextStyles.sectionTitle, maxLines = 1)
    Spacer(Modifier.width(d.space4))
    Text(meta.uppercase(), style = LauncherTextStyles.metadata, modifier = Modifier.padding(bottom = d.space1))
  }
}

@Composable
fun InputCard(
  input: InputSource,
  onAction: (LauncherAction) -> Unit,
  modifier: Modifier = Modifier,
) {
  val d = LocalLauncherDimens.current
  val id = FocusId.Input(input.id)
  val focused = LocalLauncherFocusedId.current == id
  val reducedMotion = rememberReducedMotion()
  val context = LocalContext.current
  val providerArt = remember(input.packageName, input.iconUri) {
    input.packageName?.let { pkg ->
      runCatching {
        val banner = context.packageManager.getApplicationBanner(pkg) ?: return@runCatching null
        banner.toBitmap(320, 180).asImageBitmap()
      }.getOrNull()
    }
  }
  val scale by animateFloatAsState(if (focused && !reducedMotion) 1.045f else 1f, tween(if (reducedMotion) 0 else 150), label = "inputScale")
  val shape = RoundedCornerShape(d.mediaRadius)
  Box(
    modifier
      .aspectRatio(16f / 9f)
      .graphicsLayer {
        scaleX = scale
        scaleY = scale
        // Anchor focus growth at the left edge so the dotted border of the
        // first card is never clipped by the content container.
        transformOrigin = TransformOrigin(0f, 0.5f)
      }
      .shadow(if (focused) 18.dp * d.scale else 5.dp * d.scale, shape, clip = false)
      .clip(shape)
      .background(WidgetSurface)
      .dottedFocusBorder(focused, TextPrimary, d.mediaRadius, dotDiameter = 3.dp * d.scale, inset = 2.dp * d.scale)
      .launcherFocus(id, "${input.name}, ${input.source}, ${input.status}", onAction, { onAction(LauncherAction.ActivateInput(input.id)) }),
  ) {
    if (providerArt != null) {
      // Live video thumbnails of other apps' TV inputs are not exposed by the
      // public TvInputManager API. Use the provider's real banner/icon over a
      // neutral dark surface instead of an unrelated football photo.
      Box(
        Modifier.fillMaxSize().background(
          Brush.linearGradient(listOf(Color(0xFF222827), Color(0xFF0C1010))),
        ),
      )
      Image(
        bitmap = providerArt,
        contentDescription = null,
        contentScale = ContentScale.Fit,
        modifier = Modifier.fillMaxSize().padding(8.dp * d.scale).alpha(if (focused) .95f else .78f),
      )
    } else if (input.packageName != null) {
      // No live preview / provider banner: neutral branded TV placeholder.
      Box(
        Modifier.fillMaxSize().background(
          Brush.linearGradient(listOf(Color(0xFF202726), Color(0xFF0B0E0E))),
        ),
        contentAlignment = Alignment.Center,
      ) {
        Icon(
          painterResource(input.iconRes),
          contentDescription = null,
          tint = TextPrimary.copy(alpha = .28f),
          modifier = Modifier.size(84.dp * d.scale),
        )
      }
    } else {
      Image(painterResource(input.artworkRes), null, Modifier.fillMaxSize().alpha(if (focused) 1f else .82f), contentScale = ContentScale.Crop)
    }
    Box(Modifier.fillMaxSize().background(Brush.verticalGradient(listOf(Color.Transparent, Color.Black.copy(alpha = .88f)))))
    Row(Modifier.align(Alignment.TopStart).padding(d.space3), verticalAlignment = Alignment.CenterVertically) {
      Box(Modifier.size(25.dp * d.scale).clip(CircleShape).background(Color.Black.copy(alpha = .55f)), contentAlignment = Alignment.Center) {
        Icon(painterResource(input.iconRes), null, tint = TextPrimary, modifier = Modifier.size(15.dp * d.scale))
      }
      Spacer(Modifier.width(d.space2))
      Text(input.status.uppercase(), style = LauncherTextStyles.metadata, color = TextPrimary)
    }
    Column(Modifier.align(Alignment.BottomStart).padding(d.space3)) {
      Text(input.name, style = LauncherTextStyles.mediaTitle, color = TextPrimary, maxLines = 1, overflow = TextOverflow.Ellipsis)
      Text(input.source, style = LauncherTextStyles.body, color = TextSecondary, maxLines = 1, overflow = TextOverflow.Ellipsis)
    }
  }
}

@Composable
fun MediaCard(
  item: MediaItem,
  onAction: (LauncherAction) -> Unit,
  modifier: Modifier = Modifier,
) {
  val d = LocalLauncherDimens.current
  val id = FocusId.Media(item.id)
  val focused = LocalLauncherFocusedId.current == id
  val reducedMotion = rememberReducedMotion()
  val scale by animateFloatAsState(if (focused && !reducedMotion) 1.025f else 1f, tween(if (reducedMotion) 0 else 150), label = "mediaScale")
  val shape = RoundedCornerShape(d.mediaRadius)
  val progress = item.progress.coerceIn(0f, 1f)
  val progressLabel = "${(progress * 100).toInt()} percent watched"
  Box(
    modifier
      .aspectRatio(16f / 9f)
      .graphicsLayer {
        scaleX = scale
        scaleY = scale
        // Anchor focus growth at the left edge so the dotted border of the
        // first card is never clipped by the content container.
        transformOrigin = TransformOrigin(0f, 0.5f)
      }
      .shadow(if (focused) 22.dp * d.scale else 5.dp * d.scale, shape, clip = false)
      .clip(shape)
      .background(WidgetSurface)
      .dottedFocusBorder(focused, TextPrimary, d.mediaRadius, dotDiameter = 3.dp * d.scale, inset = 2.dp * d.scale)
      .launcherFocus(id, "${item.title}, ${item.source}, ${item.remaining}, $progressLabel", onAction, { onAction(LauncherAction.ActivateMedia(item.id)) }),
  ) {
    val poster = rememberCardArtwork(item.artworkUri)
    if (poster != null) {
      Image(poster, null, Modifier.fillMaxSize(), contentScale = ContentScale.Crop)
    } else {
      Image(painterResource(item.artworkRes), null, Modifier.fillMaxSize(), contentScale = ContentScale.Crop)
    }
    Box(Modifier.fillMaxSize().background(Brush.verticalGradient(listOf(Color.Transparent, Color.Black.copy(alpha = .2f), Color.Black.copy(alpha = .94f)))))
    val context = LocalContext.current
    // TvProvider rows use the publishing package name; show the app's real
    // label ("Netflix") instead of the raw package ("com.netflix.ninja").
    val sourceLabel = remember(item.source, item.sourcePackageName) {
      item.sourcePackageName?.takeIf { it.isNotBlank() }?.let { pkg ->
        runCatching {
          context.packageManager.getApplicationLabel(context.packageManager.getApplicationInfo(pkg, 0)).toString()
        }.getOrNull()
      } ?: item.source
    }
    Text(
      sourceLabel,
      style = LauncherTextStyles.metadata,
      color = TextInverse,
      modifier = Modifier.align(Alignment.TopStart).padding(d.space3).clip(RoundedCornerShape(d.space1)).background(Color(item.sourceColorArgb)).padding(horizontal = d.space2, vertical = d.space1),
    )
    if (focused) {
      Box(Modifier.align(Alignment.Center).size(54.dp * d.scale).clip(CircleShape).background(TextPrimary), contentAlignment = Alignment.Center) {
        Icon(painterResource(R.drawable.ic_play), null, tint = SpeedRed, modifier = Modifier.size(27.dp * d.scale))
      }
    }
    Column(Modifier.align(Alignment.BottomStart).fillMaxWidth().padding(horizontal = d.space4).padding(bottom = d.space5)) {
      // Long provider titles step down slightly so they stay readable in one line.
      val titleStyle = when {
        item.title.length > 22 -> LauncherTextStyles.mediaTitle.copy(fontSize = 20.sp, lineHeight = 26.sp)
        item.title.length > 15 -> LauncherTextStyles.mediaTitle.copy(fontSize = 24.sp, lineHeight = 30.sp)
        else -> LauncherTextStyles.mediaTitle
      }
      Text(item.title, style = titleStyle, maxLines = 1, overflow = TextOverflow.Ellipsis)
      Spacer(Modifier.height(d.space1))
      Row(horizontalArrangement = Arrangement.spacedBy(d.space2)) {
        Text(item.remaining, style = LauncherTextStyles.metadata, color = TextPrimary, maxLines = 1)
        Text("· ${item.detail}", style = LauncherTextStyles.metadata, color = TextSecondary, maxLines = 1, overflow = TextOverflow.Ellipsis)
      }
    }
    Box(Modifier.align(Alignment.BottomCenter).fillMaxWidth().height(3.dp * d.scale).background(Color.Black.copy(alpha = .6f))) {
      Box(Modifier.fillMaxWidth(progress).height(3.dp * d.scale).background(SpeedRed))
    }
  }
}
