package com.speedtv.launcher.ui.insights

import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.util.LruCache
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.focusable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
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
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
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
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.speedtv.launcher.R
import com.speedtv.launcher.runtime.data.trending.MediaType
import com.speedtv.launcher.runtime.data.trending.TrendingCategory
import com.speedtv.launcher.runtime.data.trending.TrendingItem
import com.speedtv.launcher.runtime.data.trending.TrendingPeriod
import com.speedtv.launcher.runtime.data.trending.TrendingRegion
import com.speedtv.launcher.runtime.data.trending.TrendingSort
import com.speedtv.launcher.runtime.data.trending.TrendingResult
import com.speedtv.launcher.ui.components.dottedFocusBorder
import com.speedtv.launcher.ui.theme.DisplayFontFamily
import com.speedtv.launcher.ui.theme.FocusIvory
import com.speedtv.launcher.ui.theme.LauncherTextStyles
import com.speedtv.launcher.ui.theme.LocalLauncherDimens
import com.speedtv.launcher.ui.theme.Outline
import com.speedtv.launcher.ui.theme.RaisedSurface
import com.speedtv.launcher.ui.theme.TextInverse
import com.speedtv.launcher.ui.theme.TextMuted
import com.speedtv.launcher.ui.theme.TextPrimary
import com.speedtv.launcher.ui.theme.TextSecondary
import com.speedtv.launcher.ui.theme.WidgetSurface
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.net.HttpURLConnection
import java.net.URL

/**
 * Presentational Trending Movies/TV section (Nothing-style, 10-foot TV layout).
 *
 * Self-contained: no ViewModel, no navigation/focus-id wiring and no Coil. The parent owns
 * [region], [mediaType] and [state] (publish TrendingResult.Loading while a fetch is running)
 * and calls TmdbClient.fetchTrending when the selectors change.
 *
 * Test tags: trending_section, trending_heading, trending_meta, trending_region_{global|us|china},
 * trending_media_{movie|tv}, trending_loading, trending_unconfigured, trending_failure,
 * trending_empty, trending_row, trending_card_{id}, trending_footnote.
 */
@Composable
fun TrendingSection(
  region: TrendingRegion,
  mediaType: MediaType,
  state: TrendingResult,
  onRegionChange: (TrendingRegion) -> Unit,
  onMediaTypeChange: (MediaType) -> Unit,
  modifier: Modifier = Modifier,
  period: TrendingPeriod = TrendingPeriod.WEEK,
  sort: TrendingSort = TrendingSort.POPULAR,
  category: TrendingCategory = TrendingCategory.ALL,
  onPeriodChange: (TrendingPeriod) -> Unit = {},
  onSortChange: (TrendingSort) -> Unit = {},
  onCategoryChange: (TrendingCategory) -> Unit = {},
  onItemFocused: (TrendingItem) -> Unit = {},
  onItemOpen: (TrendingItem) -> Unit = {},
  onRefresh: () -> Unit = {},
) {
  val d = LocalLauncherDimens.current
  Column(modifier.fillMaxWidth().testTag("trending_section")) {
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
      Text("Trending", style = LauncherTextStyles.sectionTitle, maxLines = 1, modifier = Modifier.testTag("trending_heading"))
      Spacer(Modifier.width(d.space4))
      Text(
        metaLine(region, mediaType, state),
        style = LauncherTextStyles.metadata,
        color = TextSecondary,
        maxLines = 1,
        modifier = Modifier.testTag("trending_meta"),
      )
      Spacer(Modifier.weight(1f))
      SelectorChip(
        text = "↻ REFRESH",
        selected = false,
        tag = "trending_refresh",
        onClick = onRefresh,
      )
    }
    Spacer(Modifier.height(d.space3))
    // Each filter category gets its own labelled row so groups are easy to scan
    // and every pill can be larger for 10-foot viewing.
    Column(verticalArrangement = Arrangement.spacedBy(d.space2)) {
      FilterRow("REGION") {
        TrendingRegion.entries.forEachIndexed { index, option ->
          if (index > 0) ChipDot()
          SelectorChip(
            text = "${option.flag} ${option.label}",
            selected = option == region,
            tag = "trending_region_${option.name.lowercase()}",
            onClick = { if (option != region) onRegionChange(option) },
          )
        }
      }
      FilterRow("TYPE") {
        MediaType.entries.forEachIndexed { index, option ->
          if (index > 0) ChipDot()
          SelectorChip(
            text = option.toggleLabel,
            selected = option == mediaType,
            tag = "trending_media_${option.name.lowercase()}",
            onClick = { if (option != mediaType) onMediaTypeChange(option) },
          )
        }
      }
      FilterRow("TIME") {
        TrendingPeriod.entries.forEach { option ->
          SelectorChip(
            text = option.label,
            selected = option == period,
            tag = "trending_period_${option.name.lowercase()}",
            onClick = { if (option != period) onPeriodChange(option) },
          )
        }
      }
      FilterRow("SORT") {
        TrendingSort.entries.forEach { option ->
          SelectorChip(
            text = option.label,
            selected = option == sort,
            tag = "trending_sort_${option.name.lowercase()}",
            onClick = { if (option != sort) onSortChange(option) },
          )
        }
      }
      FilterRow("FOR", wrap = true) {
        TrendingCategory.entries.forEach { option ->
          SelectorChip(
            text = option.label,
            selected = option == category,
            tag = "trending_category_${option.name.lowercase()}",
            onClick = { if (option != category) onCategoryChange(option) },
          )
        }
      }
    }
    Spacer(Modifier.height(d.space3))

    when (state) {
      is TrendingResult.Loading -> StatusMessage("Loading trending titles…", "trending_loading")
      is TrendingResult.Unconfigured -> StatusMessage("Add TMDB API key in Settings", "trending_unconfigured")
      is TrendingResult.Failure -> StatusMessage(state.message.ifBlank { "Could not load trending titles" }, "trending_failure")
      is TrendingResult.Success -> {
        if (state.items.isEmpty()) {
          StatusMessage("No trending titles for ${region.label} right now", "trending_empty")
        } else {
          TrendingRow(state.items, onItemFocused, onItemOpen)
          val count = "%02d TITLES".format(state.items.size)
          Text(
            if (state.fromCache) "$count · CACHED" else count,
            style = LauncherTextStyles.metadata,
            color = TextMuted,
            modifier = Modifier.padding(start = d.space1).testTag("trending_footnote"),
          )
        }
      }
    }
  }
}

private fun metaLine(region: TrendingRegion, mediaType: MediaType, state: TrendingResult): String {
  val base = "${region.label} · ${mediaType.toggleLabel}"
  return when (state) {
    is TrendingResult.Success -> if (state.fromCache) "$base · CACHED" else base
    is TrendingResult.Loading -> "$base · LOADING"
    is TrendingResult.Unconfigured -> "$base · API KEY NEEDED"
    is TrendingResult.Failure -> "$base · UNAVAILABLE"
  }
}

@Composable
private fun ChipDot() {
  Text("·", style = LauncherTextStyles.metadata, color = TextMuted, maxLines = 1)
}

/**
 * One labelled filter group. By default options sit in a single row that scrolls
 * horizontally on narrow widths; [wrap] lays them out in a multi-row grid so every
 * option stays visible without scrolling (used by the longer category list).
 */
@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun FilterRow(
  label: String,
  wrap: Boolean = false,
  content: @Composable () -> Unit,
) {
  val d = LocalLauncherDimens.current
  Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
    Text(
      label,
      style = LauncherTextStyles.metadata.copy(fontSize = 14.sp, lineHeight = 18.sp),
      color = TextMuted,
      maxLines = 1,
      modifier = Modifier.width(104.dp * d.scale),
    )
    if (wrap) {
      FlowRow(
        modifier = Modifier.weight(1f),
        horizontalArrangement = Arrangement.spacedBy(d.space2),
        verticalArrangement = Arrangement.spacedBy(d.space2),
        maxItemsInEachRow = 4,
      ) { content() }
    } else {
      Row(
        Modifier.weight(1f).horizontalScroll(rememberScrollState()),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(d.space2),
      ) { content() }
    }
  }
}

/** Large focusable TV pill: ivory when focused, off-white with near-black text when selected. */
@Composable
private fun SelectorChip(
  text: String,
  selected: Boolean,
  tag: String,
  onClick: () -> Unit,
) {
  val d = LocalLauncherDimens.current
  var focused by remember { mutableStateOf(false) }
  val shape = RoundedCornerShape(d.controlRadius)
  val background = when {
    focused -> FocusIvory
    selected -> TextPrimary
    else -> RaisedSurface
  }
  // Explicit near-black on light fills so selected/focused pills stay high-contrast.
  val contentColor = when {
    focused || selected -> Color(0xFF080A0A)
    else -> TextSecondary
  }
  Box(
    Modifier
      .testTag(tag)
      .clip(shape)
      .background(background)
      .border(1.dp * d.scale, if (focused || selected) Color.Transparent else Outline, shape)
      .onFocusChanged { focused = it.isFocused }
      .clickable(
        interactionSource = remember { MutableInteractionSource() },
        indication = null,
        role = Role.Tab,
        onClick = onClick,
      )
      .padding(horizontal = 18.dp * d.scale, vertical = 9.dp * d.scale),
    contentAlignment = Alignment.Center,
  ) {
    Text(
      text,
      style = LauncherTextStyles.metadata.copy(
        fontFamily = DisplayFontFamily,
        fontSize = 16.sp,
        lineHeight = 20.sp,
        fontWeight = FontWeight.Bold,
        letterSpacing = 1.sp,
      ),
      color = contentColor,
      maxLines = 1,
    )
  }
}

@Composable
private fun StatusMessage(message: String, tag: String) {
  val d = LocalLauncherDimens.current
  Box(
    Modifier
      .fillMaxWidth()
      .clip(RoundedCornerShape(d.panelRadius))
      .background(RaisedSurface)
      .padding(horizontal = d.space5, vertical = d.space6)
      .testTag(tag),
    contentAlignment = Alignment.CenterStart,
  ) {
    Text(message, style = LauncherTextStyles.body, color = TextSecondary, maxLines = 3, overflow = TextOverflow.Ellipsis)
  }
}

@Composable
private fun TrendingRow(
  items: List<TrendingItem>,
  onItemFocused: (TrendingItem) -> Unit,
  onItemOpen: (TrendingItem) -> Unit,
) {
  val d = LocalLauncherDimens.current
  BoxWithConstraints(Modifier.fillMaxWidth()) {
    // Five 2:3 posters per full row; remaining titles scroll horizontally.
    val gap = d.space4
    val cardWidth = (maxWidth - gap * 4) / 5
    LazyRow(
      modifier = Modifier.fillMaxWidth().testTag("trending_row"),
      horizontalArrangement = Arrangement.spacedBy(gap),
      contentPadding = PaddingValues(vertical = d.focusClearance),
    ) {
      items(items, key = { "${it.mediaType.name}_${it.id}" }) { item ->
        TrendingPosterCard(
          item = item,
          modifier = Modifier.width(cardWidth).testTag("trending_card_${item.id}"),
          onFocused = { onItemFocused(item) },
          onClick = { onItemOpen(item) },
        )
      }
    }
  }
}

@Composable
private fun TrendingPosterCard(
  item: TrendingItem,
  modifier: Modifier = Modifier,
  onFocused: () -> Unit = {},
  onClick: () -> Unit = {},
) {
  val d = LocalLauncherDimens.current
  var focused by remember { mutableStateOf(false) }
  val shape = RoundedCornerShape(d.panelRadius)
  val poster = rememberTrendingPoster(item.posterUrl)
  Box(
    modifier
      .clip(shape)
      .background(WidgetSurface)
      .onFocusChanged {
        focused = it.isFocused
        if (it.isFocused) onFocused()
      }
      .clickable(
        interactionSource = remember { MutableInteractionSource() },
        indication = null,
        role = Role.Button,
        onClick = onClick,
      )
      .dottedFocusBorder(
        visible = focused,
        color = TextPrimary,
        cornerRadius = d.panelRadius,
        dotDiameter = 3.dp * d.scale,
        inset = 2.dp * d.scale,
      ),
  ) {
    Box(Modifier.fillMaxWidth().aspectRatio(2f / 3f)) {
      if (poster != null) {
        Image(
          bitmap = poster,
          contentDescription = item.title,
          contentScale = ContentScale.Crop,
          modifier = Modifier.fillMaxSize(),
        )
      } else {
        Box(
          Modifier.fillMaxSize().background(Brush.linearGradient(listOf(Color(0xFF222827), Color(0xFF0B0E0E)))),
          contentAlignment = Alignment.Center,
        ) {
          Icon(
            painterResource(R.drawable.ic_tv),
            contentDescription = null,
            tint = TextPrimary.copy(alpha = .22f),
            modifier = Modifier.size(52.dp * d.scale),
          )
        }
      }
      // Scrim keeps the title readable over bright poster art.
      Box(
        Modifier.fillMaxSize().background(
          Brush.verticalGradient(listOf(Color.Black.copy(alpha = .35f), Color.Transparent, Color.Black.copy(alpha = .92f))),
        ),
      )
      Text(
        "TMDB ${item.ratingLabel}",
        style = LauncherTextStyles.metadata,
        color = TextPrimary,
        maxLines = 1,
        modifier = Modifier
          .align(Alignment.TopStart)
          .padding(d.space2)
          .clip(RoundedCornerShape(d.space1))
          .background(Color.Black.copy(alpha = .62f))
          .padding(horizontal = d.space2, vertical = d.space1),
      )
      Column(
        Modifier.align(Alignment.BottomStart).fillMaxWidth().padding(horizontal = d.space3).padding(bottom = d.space3),
      ) {
        Text(
          item.title,
          style = LauncherTextStyles.mediaTitle.copy(fontSize = 18.sp, lineHeight = 22.sp),
          color = TextPrimary,
          maxLines = 2,
          overflow = TextOverflow.Ellipsis,
        )
        Spacer(Modifier.height(d.space1))
        Text(
          "${item.year ?: "Year N/A"} · ${item.regionLabel}",
          style = LauncherTextStyles.metadata,
          color = TextSecondary,
          maxLines = 1,
          overflow = TextOverflow.Ellipsis,
        )
      }
    }
  }
}

// ---------------------------------------------------------------------------------------------
// Self-contained poster loading (no Coil): HttpURLConnection + sampled decode + LruCache.
// ---------------------------------------------------------------------------------------------

private object TrendingPosterCache {
  /** Posters render at ~160-230 dp wide, so a 480 px edge stays sharp on 1080p without bloat. */
  const val MAX_EDGE_PX = 480
  const val MAX_ENTRIES = 32
  const val TIMEOUT_MS = 5_000
  val images = LruCache<String, ImageBitmap>(MAX_ENTRIES)
}

private fun decodeSampledPoster(bytes: ByteArray): Bitmap? {
  val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
  BitmapFactory.decodeByteArray(bytes, 0, bytes.size, bounds)
  if (bounds.outWidth <= 0 || bounds.outHeight <= 0) return null
  var sample = 1
  while (bounds.outWidth / sample > TrendingPosterCache.MAX_EDGE_PX ||
    bounds.outHeight / sample > TrendingPosterCache.MAX_EDGE_PX
  ) {
    sample *= 2
  }
  val options = BitmapFactory.Options().apply {
    inSampleSize = sample
    inPreferredConfig = Bitmap.Config.RGB_565
  }
  return BitmapFactory.decodeByteArray(bytes, 0, bytes.size, options)
}

@Composable
private fun rememberTrendingPoster(url: String?): ImageBitmap? {
  val poster by produceState<ImageBitmap?>(
    initialValue = url?.let { TrendingPosterCache.images.get(it) },
    key1 = url,
  ) {
    if (url.isNullOrBlank()) {
      value = null
      return@produceState
    }
    TrendingPosterCache.images.get(url)?.let {
      value = it
      return@produceState
    }
    value = withContext(Dispatchers.IO) {
      runCatching {
        val connection = (URL(url).openConnection() as? HttpURLConnection) ?: return@runCatching null
        try {
          connection.connectTimeout = TrendingPosterCache.TIMEOUT_MS
          connection.readTimeout = TrendingPosterCache.TIMEOUT_MS
          connection.setRequestProperty("User-Agent", "SpeedTV/1.0 (Android TV)")
          connection.setRequestProperty("Accept", "image/*")
          if (connection.responseCode !in 200..299) return@runCatching null
          val bytes = connection.inputStream.use { it.readBytes() }
          decodeSampledPoster(bytes)?.asImageBitmap()?.also { TrendingPosterCache.images.put(url, it) }
        } finally {
          connection.disconnect()
        }
      }.getOrNull()
    }
  }
  return poster
}
