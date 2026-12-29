@file:android.annotation.SuppressLint("RestrictedApi") // AndroidX DTO projection/fromCursor reader mandated by M2.

package com.speedtv.launcher.runtime.data.androidtv

import android.content.ContentResolver
import android.content.Context
import androidx.tvprovider.media.tv.Channel
import androidx.tvprovider.media.tv.PreviewProgram
import androidx.tvprovider.media.tv.TvContractCompat
import com.speedtv.launcher.R
import com.speedtv.launcher.runtime.data.RuntimeDispatchers
import com.speedtv.launcher.runtime.domain.AsyncValue
import com.speedtv.launcher.runtime.domain.ProviderDescriptor
import com.speedtv.launcher.runtime.domain.model.MediaItem
import com.speedtv.launcher.runtime.domain.model.MediaKind
import com.speedtv.launcher.runtime.domain.providers.RecommendationProvider
import kotlinx.coroutines.flow.Flow

class TvProviderRecommendationProvider(
  context: Context,
  private val dispatchers: RuntimeDispatchers = RuntimeDispatchers.Default,
  private val queryTimeoutMs: Long = 2_500L,
  override val descriptor: ProviderDescriptor = ProviderDescriptor(SOURCE_ID, 100, "Preview recommendations"),
  private val timeSource: () -> Long = System::currentTimeMillis,
) : RecommendationProvider {
  private val appContext = context.applicationContext

  override fun observeRecommendations(): Flow<AsyncValue<List<MediaItem>>> = observeTvProvider(
    context = appContext,
    dispatchers = dispatchers,
    queryTimeoutMs = queryTimeoutMs,
    sourceId = descriptor.id,
    timeSource = timeSource,
    observedUris = listOf(
      TvContractCompat.Channels.CONTENT_URI,
      TvContractCompat.PreviewPrograms.CONTENT_URI,
    ),
    query = ::queryRecommendations,
  )

  private fun queryRecommendations(resolver: ContentResolver): List<MediaItem> {
    val channels = mutableMapOf<Long, Channel>()
    resolver.query(
      TvContractCompat.Channels.CONTENT_URI,
      Channel.PROJECTION,
      null,
      null,
      null,
    )?.use { cursor ->
      while (cursor.moveToNext()) {
        try {
          val channel = Channel.fromCursor(cursor)
          if (channel.type == TvContractCompat.Channels.TYPE_PREVIEW && channel.isSearchable && channel.isBrowsable) {
            channels[channel.id] = channel
          }
        } catch (_: Exception) {
          // A malformed channel cannot make programs from healthy channels fail.
        }
      }
    } ?: throw UnavailableProviderDataException()

    var rowCount = 0
    var malformedRows = 0
    val items = mutableListOf<MediaItem>()
    resolver.query(
      TvContractCompat.PreviewPrograms.CONTENT_URI,
      PreviewProgram.PROJECTION,
      null,
      null,
      null,
    )?.use { cursor ->
      rowCount = cursor.count
      while (cursor.moveToNext()) {
        try {
          val program = PreviewProgram.fromCursor(cursor)
          val channel = channels[program.channelId]
          if (channel != null && program.isSearchable && program.isBrowsable) {
            items += program.toMediaItem(channel)
          }
        } catch (_: Exception) {
          malformedRows++
        }
      }
    } ?: throw UnavailableProviderDataException()
    android.util.Log.i(
      "SpeedTV",
      "TvProvider Preview channels=${channels.size} previewRows=$rowCount mapped=${items.size} malformed=$malformedRows",
    )
    if (items.isEmpty() && malformedRows > 0 && malformedRows == rowCount) throw MalformedProviderDataException()
    return items
  }

  private fun PreviewProgram.toMediaItem(channel: Channel): MediaItem {
    val playback = playbackDetails(durationMillis, lastPlaybackPositionMillis)
    val packageName = packageName?.takeIf { it.isNotBlank() } ?: channel.packageName
    return MediaItem(
      id = "tvprovider-preview:${packageName ?: "unknown"}:$id",
      title = title?.takeIf { it.isNotBlank() } ?: episodeTitle.orEmpty(),
      source = channel.displayName?.takeIf { it.isNotBlank() } ?: packageName ?: "TV provider",
      remaining = "",
      detail = episodeTitle ?: description.orEmpty(),
      artworkRes = R.drawable.ic_tv,
      progress = playback.first,
      sourceColorArgb = 0xFF9DB7A0L,
      sourceProviderId = SOURCE_ID,
      sourcePackageName = packageName,
      artworkUri = posterArtworkUri(posterArtUri),
      previewVideoUri = previewVideoUri?.toString(),
      playbackIntentUri = intentUri?.toString(),
      kind = MediaKind.RECOMMENDATION,
      channelId = channelId,
      programWeight = weight,
      durationMs = playback.second,
      playbackPositionMs = playback.third,
      internalProviderId = internalProviderId,
    )
  }

  companion object {
    const val SOURCE_ID = "tvprovider-preview"
  }
}
