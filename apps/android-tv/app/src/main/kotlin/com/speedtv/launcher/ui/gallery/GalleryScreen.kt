package com.speedtv.launcher.ui.gallery

import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.util.LruCache
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.focusGroup
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.staggeredgrid.LazyVerticalStaggeredGrid
import androidx.compose.foundation.lazy.staggeredgrid.StaggeredGridCells
import androidx.compose.foundation.lazy.staggeredgrid.itemsIndexed
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.ui.res.painterResource
import com.speedtv.launcher.R
import com.google.zxing.BarcodeFormat
import com.google.zxing.EncodeHintType
import com.google.zxing.qrcode.QRCodeWriter
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.paneTitle
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.speedtv.launcher.runtime.data.gallery.GalleryPhoto
import com.speedtv.launcher.runtime.data.gallery.GalleryStore
import com.speedtv.launcher.ui.theme.FocusIvory
import com.speedtv.launcher.ui.theme.LauncherTextStyles
import com.speedtv.launcher.ui.theme.LibraryBlack
import com.speedtv.launcher.ui.theme.LocalLauncherDimens
import com.speedtv.launcher.ui.theme.Outline
import com.speedtv.launcher.ui.theme.RaisedSurface
import com.speedtv.launcher.ui.theme.SpeedRed
import com.speedtv.launcher.ui.theme.TextInverse
import com.speedtv.launcher.ui.theme.TextPrimary
import com.speedtv.launcher.ui.theme.TextSecondary
import com.speedtv.launcher.ui.theme.WidgetSurface
import java.io.File
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/** Longest edge decoded for grid thumbnails; slideshow images use [GalleryStore.MAX_DISPLAY_EDGE]. */
private const val GALLERY_THUMB_MAX_EDGE = 1280

/** Bitmap cache shared by grid tiles and slideshow, bounded by actual byte count. */
private object GalleryBitmapCache {
  private const val MAX_BYTES = 64 * 1024 * 1024

  val bitmaps: LruCache<String, Bitmap> = object : LruCache<String, Bitmap>(MAX_BYTES) {
    override fun sizeOf(key: String, value: Bitmap): Int = value.allocationByteCount.coerceAtLeast(1)
  }
}

/**
 * Presentational Gallery grid in the launcher's Nothing-style TV aesthetic.
 *
 * Pure UI: the parent owns [GalleryStore], [GalleryUploadServer], lifecycle and D-pad
 * navigation into/out of this screen. This composable only renders state and reports intent
 * through [onOpenPhoto], [onStartUpload] and [onStopUpload].
 *
 * @param photos gallery photos, already ordered newest first.
 * @param uploadUrl primary LAN upload URL to show, or `null` when the server is stopped or the
 *   TV has no network address.
 * @param onOpenPhoto invoked when a tile is activated (D-pad center / tap); parent shows slideshow.
 * @param onStartUpload invoked when the upload toggle is activated while stopped.
 * @param onStopUpload invoked when the upload toggle is activated while running.
 * @param isUploadRunning whether the embedded upload server is currently listening; defaults to
 *   `uploadUrl != null` so a simple parent can pass only the URL.
 * @param uploadUrls optional full list of URLs (when the TV has several LAN addresses); the
 *   primary [uploadUrl] is shown with a "+N more" suffix.
 */
@Composable
fun GalleryGridScreen(
  photos: List<GalleryPhoto>,
  uploadUrl: String?,
  onOpenPhoto: (GalleryPhoto) -> Unit,
  onStartUpload: () -> Unit,
  onStopUpload: () -> Unit,
  modifier: Modifier = Modifier,
  isUploadRunning: Boolean = uploadUrl != null,
  uploadUrls: List<String> = listOfNotNull(uploadUrl),
  immersive: Boolean = false,
  onEnterImmersive: () -> Unit = {},
) {
  val d = LocalLauncherDimens.current
  BoxWithConstraints(
    modifier
      .fillMaxSize()
      .focusGroup()
      .semantics { paneTitle = "Gallery" }
      .testTag("gallery_grid"),
  ) {
    val side = if (immersive) d.space2 else maxWidth * d.contentSideFraction
    Column(
      Modifier.fillMaxSize().padding(
        horizontal = side,
        vertical = if (immersive) d.space2 else d.space5,
      ),
    ) {
      if (!immersive) {
        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
          Column(Modifier.weight(1f)) {
            Text("GALLERY", style = LauncherTextStyles.metadata, color = TextSecondary)
            Row(verticalAlignment = Alignment.Bottom) {
              Text("Gallery", style = LauncherTextStyles.libraryTitle)
              Spacer(Modifier.width(d.space3))
              Text(
                if (photos.size == 1) "1 PHOTO" else "${photos.size} PHOTOS",
                style = LauncherTextStyles.metadata,
                color = TextSecondary,
                modifier = Modifier.padding(bottom = d.space2),
              )
            }
          }
          UploadToggleButton(isRunning = isUploadRunning, onStart = onStartUpload, onStop = onStopUpload)
        }
        // QR code and upload hint appear only while phone upload is turned on.
        if (isUploadRunning) {
          Spacer(Modifier.height(d.space4))
          UploadHint(uploadUrl = uploadUrl, isUploadRunning = isUploadRunning, uploadUrls = uploadUrls)
        }
        Spacer(Modifier.height(d.space5))
      }

      Box(Modifier.fillMaxWidth().weight(1f)) {
        if (photos.isEmpty()) {
          GalleryEmptyState(isUploadRunning = isUploadRunning, hasUploadUrl = uploadUrl != null)
        } else {
          // Waterfall (masonry) grid: three large columns shaped by each photo's own aspect ratio.
          LazyVerticalStaggeredGrid(
            columns = StaggeredGridCells.Fixed(3),
            modifier = Modifier
              .fillMaxSize()
              .testTag("gallery_photo_grid")
              // Pressing Down while focused on a photo enters immersive full-screen.
              .onPreviewKeyEvent { event ->
                if (!immersive && event.type == KeyEventType.KeyDown && event.key == Key.DirectionDown) {
                  onEnterImmersive()
                  true
                } else {
                  false
                }
              },
            horizontalArrangement = Arrangement.spacedBy(4.dp * d.scale),
            verticalItemSpacing = 4.dp * d.scale,
            contentPadding = PaddingValues(
              top = d.space1,
              bottom = d.space2,
              start = 0.dp,
              end = 0.dp,
            ),
          ) {
            itemsIndexed(photos, key = { _, photo -> photo.id }) { index, photo ->
              GalleryPhotoTile(
                photo = photo,
                index = index,
                onClick = { onOpenPhoto(photo) },
              )
            }
          }
        }
      }
    }
  }
}

@Composable
private fun UploadToggleButton(
  isRunning: Boolean,
  onStart: () -> Unit,
  onStop: () -> Unit,
) {
  val d = LocalLauncherDimens.current
  var focused by remember { mutableStateOf(false) }
  val shape = RoundedCornerShape(d.controlRadius)
  val background = when {
    focused -> FocusIvory
    isRunning -> SpeedRed
    else -> RaisedSurface
  }
  val contentColor = if (focused) TextInverse else TextPrimary
  Row(
    Modifier
      .testTag("gallery_upload_toggle")
      .clip(shape)
      .background(background)
      .border(
        width = if (focused) 2.dp * d.scale else 1.dp * d.scale,
        color = if (focused) FocusIvory else Outline,
        shape = shape,
      )
      .onFocusChanged { focused = it.isFocused }
      .clickable(
        onClickLabel = if (isRunning) "Stop phone upload" else "Start phone upload",
        onClick = { if (isRunning) onStop() else onStart() },
      )
      .padding(d.space3),
    verticalAlignment = Alignment.CenterVertically,
    horizontalArrangement = Arrangement.Center,
  ) {
    Icon(
      painter = painterResource(R.drawable.ic_upload),
      contentDescription = if (isRunning) "Stop phone upload" else "Start phone upload",
      tint = contentColor,
      modifier = Modifier.size(24.dp * d.scale),
    )
  }
}

private fun generateUploadQr(url: String): androidx.compose.ui.graphics.ImageBitmap? = runCatching {
  val size = 512
  val matrix = QRCodeWriter().encode(
    url,
    BarcodeFormat.QR_CODE,
    size,
    size,
    mapOf(EncodeHintType.MARGIN to 1),
  )
  val bitmap = Bitmap.createBitmap(matrix.width, matrix.height, Bitmap.Config.ARGB_8888)
  for (y in 0 until matrix.height) {
    for (x in 0 until matrix.width) {
      bitmap.setPixel(x, y, if (matrix[x, y]) android.graphics.Color.BLACK else android.graphics.Color.WHITE)
    }
  }
  bitmap.asImageBitmap()
}.getOrNull()

@Composable
private fun UploadHint(
  uploadUrl: String?,
  isUploadRunning: Boolean,
  uploadUrls: List<String>,
) {
  val d = LocalLauncherDimens.current
  val urls = if (uploadUrls.isNotEmpty()) uploadUrls else listOfNotNull(uploadUrl)
  val qr = remember(urls.firstOrNull(), isUploadRunning) {
    if (isUploadRunning) urls.firstOrNull()?.let(::generateUploadQr) else null
  }
  val label: String
  val value: String
  when {
    isUploadRunning && urls.isNotEmpty() -> {
      label = "Upload from phone:"
      value = urls.first() + if (urls.size > 1) "  (+${urls.size - 1} more)" else ""
    }
    isUploadRunning -> {
      label = "Upload from phone:"
      value = "Connect this TV and your phone to the same Wi-Fi network"
    }
    else -> {
      label = "Phone upload is off."
      value = "Start it to add photos from your phone's browser"
    }
  }
  Row(
    Modifier
      .fillMaxWidth()
      .clip(RoundedCornerShape(d.panelRadius))
      .background(WidgetSurface)
      .padding(horizontal = d.space4, vertical = d.space3)
      .testTag("gallery_upload_hint"),
    verticalAlignment = Alignment.CenterVertically,
  ) {
    if (qr != null) {
      Image(
        bitmap = qr,
        contentDescription = "QR code to upload photos from your phone",
        contentScale = ContentScale.Fit,
        modifier = Modifier.size(120.dp * d.scale).clip(RoundedCornerShape(6.dp * d.scale)),
      )
      Spacer(Modifier.width(d.space4))
    } else {
      Box(
        Modifier
          .size(d.space2)
          .clip(CircleShape)
          .background(if (isUploadRunning) SpeedRed else Outline),
      )
      Spacer(Modifier.width(d.space3))
    }
    Text(label, style = LauncherTextStyles.metadata, color = TextSecondary)
    Spacer(Modifier.width(d.space3))
    Text(
      text = value,
      style = LauncherTextStyles.metadata,
      color = if (isUploadRunning && urls.isNotEmpty()) TextPrimary else TextSecondary,
      maxLines = 1,
      overflow = TextOverflow.Ellipsis,
      modifier = Modifier.weight(1f),
    )
  }
}

@Composable
private fun GalleryEmptyState(
  isUploadRunning: Boolean,
  hasUploadUrl: Boolean,
) {
  val d = LocalLauncherDimens.current
  Box(
    Modifier.fillMaxSize().testTag("gallery_empty"),
    contentAlignment = Alignment.Center,
  ) {
    Column(
      modifier = Modifier.widthIn(max = 520.dp * d.scale),
      horizontalAlignment = Alignment.CenterHorizontally,
    ) {
      Box(
        Modifier
          .size(84.dp * d.scale)
          .clip(RoundedCornerShape(d.mediaRadius))
          .background(WidgetSurface)
          .border(1.dp * d.scale, Outline, RoundedCornerShape(d.mediaRadius)),
        contentAlignment = Alignment.Center,
      ) {
        Box(Modifier.size(d.space3).clip(CircleShape).background(SpeedRed))
      }
      Spacer(Modifier.height(d.space5))
      Text("Waiting for photos", style = LauncherTextStyles.sectionTitle, textAlign = TextAlign.Center)
      Spacer(Modifier.height(d.space2))
      Text(
        text = when {
          isUploadRunning && hasUploadUrl ->
            "Open the upload address on your phone, choose photos, and they will appear here."
          isUploadRunning ->
            "Phone upload is on. Connect this TV and your phone to the same Wi-Fi network."
          else ->
            "Start phone upload, then choose photos from your phone's browser."
        },
        style = LauncherTextStyles.body,
        color = TextSecondary,
        textAlign = TextAlign.Center,
      )
    }
  }
}

@Composable
private fun GalleryPhotoTile(
  photo: GalleryPhoto,
  index: Int,
  onClick: () -> Unit,
) {
  val d = LocalLauncherDimens.current
  var focused by remember { mutableStateOf(false) }
  val scale by animateFloatAsState(
    targetValue = 1f,
    animationSpec = tween(durationMillis = 150),
    label = "galleryTileScale",
  )
  val shape = RectangleShape
  val title = photo.name?.takeIf { it.isNotBlank() } ?: "Photo ${index + 1}"
  val thumbnail = rememberGalleryBitmap(photo.displayFile, GALLERY_THUMB_MAX_EDGE, Bitmap.Config.ARGB_8888)
  val aspect = when {
    photo.displayWidth > 0 && photo.displayHeight > 0 ->
      (photo.displayWidth.toFloat() / photo.displayHeight.toFloat()).coerceIn(0.55f, 2.1f)
    thumbnail != null && thumbnail.height > 0 ->
      (thumbnail.width.toFloat() / thumbnail.height).coerceIn(0.55f, 2.1f)
    else -> 16f / 9f
  }

  Box(
    Modifier
      .aspectRatio(aspect)
      .graphicsLayer {
        scaleX = scale
        scaleY = scale
      }
      .clip(shape)
      .background(WidgetSurface)
      .then(
        if (focused) {
          Modifier.border(2.dp * d.scale, FocusIvory.copy(alpha = .65f), shape)
        } else {
          Modifier
        },
      )
      .testTag("gallery_tile_${photo.id}")
      .onFocusChanged { focused = it.isFocused }
      .clickable(onClickLabel = "Open photo", onClick = onClick)
      .semantics { contentDescription = "Photo $title" },
  ) {
    if (thumbnail != null) {
      Image(
        bitmap = thumbnail,
        contentDescription = null,
        contentScale = ContentScale.Crop,
        modifier = Modifier.fillMaxSize(),
      )
    }
  }
}

/**
 * Full-screen photo view for the TV slideshow: black backdrop, the photo letterboxed with
 * [ContentScale.Fit] and an optional caption. Next/previous input and paging through the photo
 * list are handled by the parent (for example with `onPreviewKeyEvent` on a parent Box).
 */
@Composable
fun GallerySlideshow(
  photo: GalleryPhoto,
  modifier: Modifier = Modifier,
) {
  val d = LocalLauncherDimens.current
  val bitmap = rememberGalleryBitmap(
    file = photo.displayFile,
    maxEdge = GalleryStore.MAX_DISPLAY_EDGE,
    config = Bitmap.Config.ARGB_8888,
  )
  Box(
    modifier
      .fillMaxSize()
      .background(Color.Black)
      .testTag("gallery_slideshow"),
    contentAlignment = Alignment.Center,
  ) {
    if (bitmap != null) {
      Image(
        bitmap = bitmap,
        contentDescription = photo.name ?: "Gallery photo",
        contentScale = ContentScale.Fit,
        modifier = Modifier.fillMaxSize(),
      )
    } else {
      Text("Loading photoâ€¦", style = LauncherTextStyles.metadata, color = TextSecondary)
    }
    val caption = photo.name?.takeIf { it.isNotBlank() }
    if (caption != null) {
      Box(
        Modifier
          .align(Alignment.BottomCenter)
          .fillMaxWidth()
          .height(120.dp * d.scale)
          .background(
            Brush.verticalGradient(
              listOf(Color.Transparent, Color.Black.copy(alpha = .72f)),
            ),
          ),
      )
      Text(
        text = caption,
        style = LauncherTextStyles.body,
        color = TextPrimary,
        maxLines = 1,
        overflow = TextOverflow.Ellipsis,
        modifier = Modifier
          .align(Alignment.BottomStart)
          .fillMaxWidth()
          .padding(horizontal = d.space8, vertical = d.space6),
      )
    }
  }
}

/**
 * Decodes [file] off the main thread, subsampled so its longest edge is at most [maxEdge], and
 * caches the bitmap in [GalleryBitmapCache]. Returns `null` while loading or when decoding fails.
 */
@Composable
private fun rememberGalleryBitmap(
  file: File?,
  maxEdge: Int,
  config: Bitmap.Config,
): ImageBitmap? {
  val key = file?.let { "${it.absolutePath}|${it.lastModified()}|${it.length()}|$maxEdge|${config.name}" }
  val bitmap by produceState<Bitmap?>(
    initialValue = key?.let { GalleryBitmapCache.bitmaps.get(it) },
    key1 = key,
  ) {
    if (key == null || file == null) {
      value = null
      return@produceState
    }
    GalleryBitmapCache.bitmaps.get(key)?.let {
      value = it
      return@produceState
    }
    // Drop any previous photo's bitmap while the new file decodes so it never flashes.
    value = null
    value = withContext(Dispatchers.IO) {
      runCatching {
        val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        BitmapFactory.decodeFile(file.absolutePath, bounds)
        if (bounds.outWidth <= 0 || bounds.outHeight <= 0) return@runCatching null
        val options = BitmapFactory.Options().apply {
          inSampleSize = GalleryStore.computeInSampleSize(bounds.outWidth, bounds.outHeight, maxEdge)
          inPreferredConfig = config
        }
        BitmapFactory.decodeFile(file.absolutePath, options)
      }.getOrNull()?.also { GalleryBitmapCache.bitmaps.put(key, it) }
    }
  }
  return remember(bitmap) { bitmap?.asImageBitmap() }
}
