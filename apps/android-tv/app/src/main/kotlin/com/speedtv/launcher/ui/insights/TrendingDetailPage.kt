package com.speedtv.launcher.ui.insights

import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.util.LruCache
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.focusable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.speedtv.launcher.runtime.data.trending.MediaType
import com.speedtv.launcher.runtime.data.trending.TrendingDetails
import com.speedtv.launcher.runtime.data.trending.TrendingDetailsResult
import com.speedtv.launcher.runtime.data.trending.TrendingItem
import com.speedtv.launcher.ui.components.dottedFocusBorder
import com.speedtv.launcher.ui.theme.DisplayFontFamily
import com.speedtv.launcher.ui.theme.FocusIvory
import com.speedtv.launcher.ui.theme.LauncherTextStyles
import com.speedtv.launcher.ui.theme.LocalLauncherDimens
import com.speedtv.launcher.ui.theme.Outline
import com.speedtv.launcher.ui.theme.RaisedSurface
import com.speedtv.launcher.ui.theme.SpeedRed
import com.speedtv.launcher.ui.theme.TextMuted
import com.speedtv.launcher.ui.theme.TextPrimary
import com.speedtv.launcher.ui.theme.TextSecondary
import com.speedtv.launcher.ui.theme.WidgetSurface
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.net.HttpURLConnection
import java.net.URL

/**
 * Full movie / TV detail page opened by pressing OK on a Trending poster.
 * Shows a backdrop hero (poster, title, meta, genres, tagline, synopsis) plus cast and
 * release/runtime/country facts. Back returns to the Insights/Trending page.
 * Test tags: trending_detail, trending_detail_back, trending_detail_title, trending_detail_meta,
 * trending_detail_overview, trending_detail_cast, trending_detail_facts, trending_detail_loading,
 * trending_detail_failure.
 */
@Composable
fun TrendingDetailPage(
  item: TrendingItem,
  state: TrendingDetailsResult,
  onBack: () -> Unit,
  modifier: Modifier = Modifier,
) {
  val d = LocalLauncherDimens.current
  val details: TrendingDetails? = (state as? TrendingDetailsResult.Success)?.details
  val backdropUrl = details?.backdropUrl ?: item.backdropUrl
  val backdrop = rememberDetailImage(backdropUrl, maxEdgePx = 960)
  val backFocus = remember { FocusRequester() }
  var backFocused by remember { mutableStateOf(false) }

  LaunchedEffect(Unit) {
    runCatching { backFocus.requestFocus() }
  }

  Column(modifier.fillMaxWidth().testTag("trending_detail")) {
    // Top bar: Back pill (auto-focused) + section label.
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
      val shape = RoundedCornerShape(d.controlRadius)
      Row(
        Modifier
          .testTag("trending_detail_back")
          .clip(shape)
          .background(if (backFocused) FocusIvory else RaisedSurface)
          .border(1.dp * d.scale, if (backFocused) Color.Transparent else Outline, shape)
          .onFocusChanged { backFocused = it.isFocused }
          .focusRequester(backFocus)
          .focusable()
          .clickable(
            interactionSource = remember { MutableInteractionSource() },
            indication = null,
            role = Role.Button,
            onClick = onBack,
          )
          .padding(horizontal = 18.dp * d.scale, vertical = 9.dp * d.scale),
        verticalAlignment = Alignment.CenterVertically,
      ) {
        Text(
          "← BACK",
          style = LauncherTextStyles.metadata.copy(
            fontFamily = DisplayFontFamily,
            fontSize = 16.sp,
            lineHeight = 20.sp,
            fontWeight = FontWeight.Bold,
            letterSpacing = 1.sp,
          ),
          color = if (backFocused) Color(0xFF080A0A) else TextPrimary,
          maxLines = 1,
        )
      }
      Spacer(Modifier.width(d.space4))
      Text(
        if (item.mediaType == MediaType.MOVIE) "MOVIE DETAILS" else "TV DETAILS",
        style = LauncherTextStyles.metadata.copy(fontSize = 13.sp, lineHeight = 16.sp, letterSpacing = 1.6.sp),
        color = TextMuted,
        maxLines = 1,
      )
      Spacer(Modifier.width(d.space3))
      Box(Modifier.height(8.dp * d.scale).width(8.dp * d.scale).clip(CircleShape).background(SpeedRed))
    }
    Spacer(Modifier.height(d.space3))

    // Backdrop hero with scrim.
    val heroShape = RoundedCornerShape(d.panelRadius)
    Box(
      Modifier
        .fillMaxWidth()
        .height(218.dp * d.scale)
        .clip(heroShape)
        .background(WidgetSurface)
        .border(1.dp * d.scale, Outline, heroShape),
    ) {
      if (backdrop != null) {
        Image(
          bitmap = backdrop,
          contentDescription = item.title,
          contentScale = ContentScale.Crop,
          modifier = Modifier.fillMaxSize(),
        )
      }
      Box(
        Modifier.fillMaxSize().background(
          Brush.horizontalGradient(
            listOf(Color.Black.copy(alpha = .94f), Color.Black.copy(alpha = .80f), Color.Black.copy(alpha = .62f)),
          ),
        ),
      )
      Row(
        Modifier.fillMaxSize().padding(d.space4),
        verticalAlignment = Alignment.CenterVertically,
      ) {
        val poster = rememberDetailImage(details?.posterUrl ?: item.posterUrl, maxEdgePx = 480)
        Box(
          Modifier
            .height(184.dp * d.scale)
            .aspectRatio(2f / 3f)
            .clip(RoundedCornerShape(d.controlRadius))
            .background(RaisedSurface)
            .border(1.dp * d.scale, Outline, RoundedCornerShape(d.controlRadius)),
        ) {
          if (poster != null) {
            Image(
              bitmap = poster,
              contentDescription = item.title,
              contentScale = ContentScale.Crop,
              modifier = Modifier.fillMaxSize(),
            )
          }
        }
        Spacer(Modifier.width(d.space5))
        Column(Modifier.weight(1f)) {
          Text(
            details?.title ?: item.title,
            style = LauncherTextStyles.sectionTitle,
            color = TextPrimary,
            maxLines = 2,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier.testTag("trending_detail_title"),
          )
          Spacer(Modifier.height(d.space1))
          val meta = buildList {
            add(item.mediaType.toggleLabel)
            val date = details?.releaseDate ?: item.releaseDate
            add(date?.takeIf { it.isNotBlank() } ?: "Date N/A")
            add("TMDB ${details?.ratingLabel ?: item.ratingLabel}")
            details?.let { d2 ->
              if (d2.voteCount > 0) add("${d2.voteCount} VOTES")
              d2.runtimeLabel?.let { add(it) }
              d2.seasonsLabel?.let { add(it) }
              d2.status?.let { add(it.uppercase()) }
            }
          }.joinToString(" · ")
          Text(
            meta,
            style = LauncherTextStyles.metadata.copy(fontFamily = DisplayFontFamily, fontSize = 15.sp, lineHeight = 19.sp, fontWeight = FontWeight.Bold),
            color = TextSecondary,
            maxLines = 2,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier.testTag("trending_detail_meta"),
          )
          when (state) {
            is TrendingDetailsResult.Loading -> {
              Spacer(Modifier.height(d.space3))
              Text(
                "LOADING FULL DETAILS…",
                style = LauncherTextStyles.metadata.copy(fontSize = 13.sp, lineHeight = 17.sp, letterSpacing = 1.2.sp),
                color = TextMuted,
                modifier = Modifier.testTag("trending_detail_loading"),
              )
            }
            is TrendingDetailsResult.Failure -> {
              Spacer(Modifier.height(d.space2))
              Text(
                state.message.ifBlank { "Could not load details" },
                style = LauncherTextStyles.metadata.copy(fontSize = 13.sp, lineHeight = 17.sp),
                color = SpeedRed,
                maxLines = 2,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.testTag("trending_detail_failure"),
              )
            }
            is TrendingDetailsResult.Success -> {
              val genres = details?.genres.orEmpty()
              val tagline = details?.tagline
              if (genres.isNotEmpty() || !tagline.isNullOrBlank()) {
                Spacer(Modifier.height(d.space2))
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(d.space2)) {
                  genres.take(4).forEach { genre ->
                    Box(
                      Modifier
                        .clip(RoundedCornerShape(d.controlRadius))
                        .background(WidgetSurface)
                        .border(1.dp * d.scale, Outline, RoundedCornerShape(d.controlRadius))
                        .padding(horizontal = d.space3, vertical = d.space1),
                    ) {
                      Text(
                        genre.uppercase(),
                        style = LauncherTextStyles.metadata.copy(fontFamily = DisplayFontFamily, fontSize = 13.sp, lineHeight = 16.sp, letterSpacing = 1.sp),
                        color = TextPrimary,
                        maxLines = 1,
                      )
                    }
                  }
                  if (!tagline.isNullOrBlank()) {
                    Spacer(Modifier.width(d.space2))
                    Text(
                      "“$tagline”",
                      style = LauncherTextStyles.metadata.copy(fontSize = 13.sp, lineHeight = 17.sp),
                      color = TextSecondary,
                      maxLines = 1,
                      overflow = TextOverflow.Ellipsis,
                    )
                  }
                }
              }
              Spacer(Modifier.height(d.space2))
              Text(
                (details?.overview ?: item.overview).ifBlank { "No synopsis available for this title." },
                style = LauncherTextStyles.body.copy(fontSize = 15.sp, lineHeight = 19.sp),
                color = TextPrimary,
                maxLines = 5,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.testTag("trending_detail_overview"),
              )
            }
          }
        }
      }
    }
    Spacer(Modifier.height(d.space3))

    // Bottom facts: cast + release / status / region details.
    val facts = (state as? TrendingDetailsResult.Success)?.details
    Row(Modifier.fillMaxWidth().weight(1f), horizontalArrangement = Arrangement.spacedBy(d.space3)) {
      DetailCard(title = "TOP CAST", tag = "trending_detail_cast", modifier = Modifier.weight(1.35f)) {
        val cast = facts?.cast.orEmpty().take(5)
        if (cast.isEmpty()) {
          Text(
            if (state is TrendingDetailsResult.Loading) "Loading cast…" else "Cast information not available.",
            style = LauncherTextStyles.metadata.copy(fontSize = 14.sp, lineHeight = 18.sp),
            color = TextMuted,
          )
        } else {
          Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(d.space4)) {
            cast.chunked(3).forEach { column ->
              Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(d.space1)) {
                column.forEach { member ->
                  Text(
                    member.name,
                    style = LauncherTextStyles.body.copy(fontSize = 14.sp, lineHeight = 17.sp, fontWeight = FontWeight.Bold),
                    color = TextPrimary,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                  )
                  Text(
                    member.character?.takeIf { it.isNotBlank() } ?: "—",
                    style = LauncherTextStyles.metadata.copy(fontSize = 12.sp, lineHeight = 15.sp),
                    color = TextSecondary,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                  )
                }
              }
            }
          }
        }
      }
      DetailCard(title = "RELEASE & FACTS", tag = "trending_detail_facts", modifier = Modifier.weight(1f)) {
        val rows = buildList {
          facts?.releaseDate?.takeIf { it.isNotBlank() }?.let { add("RELEASE DATE" to it) }
          facts?.status?.takeIf { it.isNotBlank() }?.let { add("STATUS" to it.uppercase()) }
          facts?.runtimeLabel?.let { add("RUNTIME" to it) }
          facts?.seasonsLabel?.let { add("SEASONS" to it) }
          facts?.countries?.takeIf { it.isNotEmpty() }?.let { add("COUNTRY" to it.joinToString(", ")) }
          add("TMDB SCORE" to "${facts?.ratingLabel ?: item.ratingLabel} / 10")
        }
        Column(verticalArrangement = Arrangement.spacedBy(d.space1)) {
          rows.forEach { (label, value) ->
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
              Text(
                label,
                style = LauncherTextStyles.metadata.copy(fontSize = 11.sp, lineHeight = 15.sp, letterSpacing = 1.sp),
                color = TextMuted,
                maxLines = 1,
                modifier = Modifier.width(108.dp * d.scale),
              )
              Text(
                value,
                style = LauncherTextStyles.metadata.copy(fontFamily = DisplayFontFamily, fontSize = 14.sp, lineHeight = 17.sp, fontWeight = FontWeight.Bold),
                color = TextPrimary,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
              )
            }
          }
        }
      }
    }
  }
}

@Composable
private fun DetailCard(
  title: String,
  tag: String,
  modifier: Modifier = Modifier,
  content: @Composable () -> Unit,
) {
  val d = LocalLauncherDimens.current
  val shape = RoundedCornerShape(d.panelRadius)
  Column(
    modifier
      .fillMaxHeight()
      .clip(shape)
      .background(RaisedSurface)
      .border(1.dp * d.scale, Outline, shape)
      .padding(horizontal = d.space4, vertical = d.space3)
      .testTag(tag),
  ) {
    Text(
      title,
      style = LauncherTextStyles.metadata.copy(fontSize = 12.sp, lineHeight = 15.sp, letterSpacing = 1.4.sp),
      color = TextMuted,
      maxLines = 1,
    )
    Spacer(Modifier.height(d.space2))
    content()
  }
}

// ---------------------------------------------------------------------------------------------
// Detail image loading (backdrop w780 / poster w500) without Coil.
// ---------------------------------------------------------------------------------------------

private object DetailImageCache {
  const val MAX_ENTRIES = 12
  const val TIMEOUT_MS = 6_000
  val images = LruCache<String, ImageBitmap>(MAX_ENTRIES)
}

private fun decodeSampledDetail(bytes: ByteArray, maxEdgePx: Int): Bitmap? {
  val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
  BitmapFactory.decodeByteArray(bytes, 0, bytes.size, bounds)
  if (bounds.outWidth <= 0 || bounds.outHeight <= 0) return null
  var sample = 1
  while (bounds.outWidth / sample > maxEdgePx || bounds.outHeight / sample > maxEdgePx) sample *= 2
  val options = BitmapFactory.Options().apply {
    inSampleSize = sample
    inPreferredConfig = Bitmap.Config.RGB_565
  }
  return BitmapFactory.decodeByteArray(bytes, 0, bytes.size, options)
}

@Composable
private fun rememberDetailImage(url: String?, maxEdgePx: Int): ImageBitmap? {
  val cacheKey = "$maxEdgePx:$url"
  val image by produceState<ImageBitmap?>(
    initialValue = url?.let { DetailImageCache.images.get(cacheKey) },
    key1 = cacheKey,
  ) {
    if (url.isNullOrBlank()) {
      value = null
      return@produceState
    }
    DetailImageCache.images.get(cacheKey)?.let {
      value = it
      return@produceState
    }
    value = withContext(Dispatchers.IO) {
      runCatching {
        val connection = (URL(url).openConnection() as? HttpURLConnection) ?: return@runCatching null
        try {
          connection.connectTimeout = DetailImageCache.TIMEOUT_MS
          connection.readTimeout = DetailImageCache.TIMEOUT_MS
          connection.setRequestProperty("User-Agent", "SpeedTV/1.0 (Android TV)")
          connection.setRequestProperty("Accept", "image/*")
          if (connection.responseCode !in 200..299) return@runCatching null
          val bytes = connection.inputStream.use { it.readBytes() }
          decodeSampledDetail(bytes, maxEdgePx)?.asImageBitmap()?.also { DetailImageCache.images.put(cacheKey, it) }
        } finally {
          connection.disconnect()
        }
      }.getOrNull()
    }
  }
  return image
}
