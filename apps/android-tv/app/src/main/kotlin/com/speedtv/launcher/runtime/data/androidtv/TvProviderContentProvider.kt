@file:android.annotation.SuppressLint("RestrictedApi") // AndroidX DTO projection/fromCursor reader mandated by M2.

package com.speedtv.launcher.runtime.data.androidtv

import android.content.Context
import androidx.tvprovider.media.tv.TvContractCompat
import androidx.tvprovider.media.tv.WatchNextProgram
import com.speedtv.launcher.R
import com.speedtv.launcher.runtime.data.RuntimeDispatchers
import com.speedtv.launcher.runtime.data.watchingapi.packageFromIntentUri
import com.speedtv.launcher.runtime.domain.AsyncValue
import com.speedtv.launcher.runtime.domain.ProviderDescriptor
import com.speedtv.launcher.runtime.domain.model.MediaItem
import com.speedtv.launcher.runtime.domain.model.MediaKind
import com.speedtv.launcher.runtime.domain.model.WatchNextType
import com.speedtv.launcher.runtime.domain.providers.ContentProvider
import kotlinx.coroutines.flow.Flow

class TvProviderContentProvider(
  context: Context,
  private val dispatchers: RuntimeDispatchers = RuntimeDispatchers.Default,
  private val queryTimeoutMs: Long = 2_500L,
  override val descriptor: ProviderDescriptor = ProviderDescriptor(SOURCE_ID, 100, "Watch Next"),
  private val timeSource: () -> Long = System::currentTimeMillis,
) : ContentProvider {
  private val appContext = context.applicationContext

  override fun observeContinueWatching(): Flow<AsyncValue<List<MediaItem>>> = observeTvProvider(
    context = appContext,
    dispatchers = dispatchers,
    queryTimeoutMs = queryTimeoutMs,
    sourceId = descriptor.id,
    timeSource = timeSource,
    observedUris = listOf(TvContractCompat.WatchNextPrograms.CONTENT_URI),
    query = ::queryWatchNext,
  )

  private fun queryWatchNext(resolver: android.content.ContentResolver): List<MediaItem> {
    var rowCount = 0
    var malformedRows = 0
    val items = mutableListOf<MediaItem>()
    resolver.query(
      TvContractCompat.WatchNextPrograms.CONTENT_URI,
      WatchNextProgram.PROJECTION,
      null,
      null,
      null,
    )?.use { cursor ->
      rowCount = cursor.count
      while (cursor.moveToNext()) {
        try {
          items += WatchNextProgram.fromCursor(cursor).toMediaItem()
        } catch (_: Exception) {
          malformedRows++
        }
      }
    } ?: throw UnavailableProviderDataException()
    android.util.Log.i("SpeedTV", "TvProvider WatchNext rows=$rowCount mapped=${items.size} malformed=$malformedRows")
    if (items.isEmpty() && malformedRows > 0 && malformedRows == rowCount) throw MalformedProviderDataException()
    return items
  }

  private fun WatchNextProgram.toMediaItem(): MediaItem {
    val playback = playbackDetails(durationMillis, lastPlaybackPositionMillis)
    val packageName = packageName?.takeIf { it.isNotBlank() } ?: packageFromIntentUri(intentUri?.toString())
    val watchNextTypeValue = when (watchNextType) {
      TvContractCompat.WatchNextPrograms.WATCH_NEXT_TYPE_CONTINUE -> WatchNextType.CONTINUE
      TvContractCompat.WatchNextPrograms.WATCH_NEXT_TYPE_NEXT -> WatchNextType.NEXT
      TvContractCompat.WatchNextPrograms.WATCH_NEXT_TYPE_NEW -> WatchNextType.NEW
      TvContractCompat.WatchNextPrograms.WATCH_NEXT_TYPE_WATCHLIST -> WatchNextType.WATCHLIST
      else -> null
    }
    return MediaItem(
      id = "tvprovider:${packageName ?: "unknown"}:$id",
      title = title?.takeIf { it.isNotBlank() } ?: episodeTitle.orEmpty(),
      source = packageName ?: "TV provider",
      remaining = remainingText(playback.second, playback.third),
      detail = episodeTitle ?: seasonTitle ?: description.orEmpty(),
      artworkRes = R.drawable.ic_tv,
      progress = playback.first,
      sourceColorArgb = 0xFF9AA8FFL,
      sourceProviderId = SOURCE_ID,
      sourcePackageName = packageName,
      artworkUri = posterArtworkUri(posterArtUri),
      playbackIntentUri = intentUri?.toString(),
      kind = MediaKind.CONTINUE_WATCHING,
      watchNextType = watchNextTypeValue,
      lastEngagementTimeMs = lastEngagementTimeUtcMillis.takeIf { it > 0L },
      durationMs = playback.second,
      playbackPositionMs = playback.third,
      internalProviderId = internalProviderId,
      contentType = programContentType(type, isLive = false, fallback = "unknown"),
      isLive = false,
      contentId = contentId?.takeIf { it.isNotBlank() },
      thumbnailUri = posterArtworkUri(thumbnailUri),
    )
  }

  companion object {
    const val SOURCE_ID = "tvprovider-watch-next"
  }
}
