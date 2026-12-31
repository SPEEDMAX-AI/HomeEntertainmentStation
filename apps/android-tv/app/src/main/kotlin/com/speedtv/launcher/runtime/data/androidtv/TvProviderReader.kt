package com.speedtv.launcher.runtime.data.androidtv

import android.content.ContentResolver
import android.content.Context
import android.database.ContentObserver
import android.net.Uri
import android.os.Handler
import android.os.Looper
import com.speedtv.launcher.runtime.data.RuntimeDispatchers
import com.speedtv.launcher.runtime.domain.AsyncValue
import com.speedtv.launcher.runtime.domain.ProviderError
import com.speedtv.launcher.runtime.domain.ProviderErrorReason
import com.speedtv.launcher.runtime.domain.model.MediaItem
import com.speedtv.launcher.runtime.domain.toProviderError
import java.util.concurrent.atomic.AtomicLong
import kotlinx.coroutines.channels.awaitClose
import kotlinx.coroutines.flow.callbackFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.withTimeout

internal class MalformedProviderDataException : Exception("Provider rows could not be parsed")
internal class UnavailableProviderDataException : Exception("Provider cursor is unavailable")

internal fun observeTvProvider(
  context: Context,
  dispatchers: RuntimeDispatchers,
  queryTimeoutMs: Long,
  sourceId: String,
  timeSource: () -> Long,
  observedUris: List<Uri>,
  query: (ContentResolver) -> List<MediaItem>,
) = callbackFlow<AsyncValue<List<MediaItem>>> {
  val appContext = context.applicationContext
  val access = TvProviderAccess(appContext)
  val generation = AtomicLong()
  fun refresh() {
    val requestGeneration = generation.incrementAndGet()
    launch(dispatchers.io) {
      val result = try {
        access.failure()?.let { throw ProviderAccessException(it) }
        withTimeout(queryTimeoutMs) {
          AsyncValue.Success(query(appContext.contentResolver), sourceId, timeSource())
        }
      } catch (error: ProviderAccessException) {
        AsyncValue.Failure(error.providerError)
      } catch (_: MalformedProviderDataException) {
        AsyncValue.Failure(ProviderError(ProviderErrorReason.MALFORMED_DATA, "TvProvider returned malformed rows"))
      } catch (_: UnavailableProviderDataException) {
        AsyncValue.Failure(ProviderError(ProviderErrorReason.UNAVAILABLE, "TvProvider cursor is unavailable"))
      } catch (_: IllegalArgumentException) {
        AsyncValue.Failure(ProviderError(ProviderErrorReason.UNAVAILABLE, "TvProvider URI is unavailable"))
      } catch (error: Exception) {
        if (error is kotlinx.coroutines.CancellationException && error !is kotlinx.coroutines.TimeoutCancellationException) throw error
        AsyncValue.Failure(error.toProviderError())
      }
      if (generation.get() == requestGeneration) trySend(result)
    }
  }

  val observer = object : ContentObserver(Handler(Looper.getMainLooper())) {
    override fun onChange(selfChange: Boolean) = refresh()
    override fun onChange(selfChange: Boolean, uri: Uri?) = refresh()
  }
  val registeredUris = mutableListOf<Uri>()
  try {
    observedUris.forEach { uri ->
      appContext.contentResolver.registerContentObserver(uri, true, observer)
      registeredUris += uri
    }
  } catch (error: Exception) {
    registeredUris.forEach { appContext.contentResolver.unregisterContentObserver(observer) }
    registeredUris.clear()
    trySend(AsyncValue.Failure(error.toProviderError()))
  }

  trySend(AsyncValue.Loading())
  refresh()
  awaitClose {
    if (registeredUris.isNotEmpty()) appContext.contentResolver.unregisterContentObserver(observer)
  }
}

private class ProviderAccessException(
  val providerError: ProviderError,
) : Exception(providerError.diagnostic)

/** Poster art can be content://, file:// or (with INTERNET) http(s)://. */
internal fun posterArtworkUri(uri: Uri?): String? = uri?.toString()?.takeIf { it.isNotBlank() }

/** Extracts `package=<pkg>` from an intent:// URI when the provider did not set packageName. */
internal fun packageFromIntentUri(uri: String?): String? {
  if (uri.isNullOrBlank()) return null
  val match = Regex("[?&#;]package=([A-Za-z0-9_.]+)").find(uri) ?: return null
  return match.groupValues[1].takeIf { it.contains('.') }
}

/** Maps a TvProvider program type (+ live flag) to the Watching API contentType enum. */
internal fun programContentType(type: Int, isLive: Boolean, fallback: String): String {
  if (isLive) return "live"
  return when (type) {
    androidx.tvprovider.media.tv.TvContractCompat.PreviewProgramColumns.TYPE_MOVIE -> "movie"
    androidx.tvprovider.media.tv.TvContractCompat.PreviewProgramColumns.TYPE_TV_SERIES -> "series"
    androidx.tvprovider.media.tv.TvContractCompat.PreviewProgramColumns.TYPE_TV_SEASON -> "series"
    androidx.tvprovider.media.tv.TvContractCompat.PreviewProgramColumns.TYPE_TV_EPISODE -> "episode"
    androidx.tvprovider.media.tv.TvContractCompat.PreviewProgramColumns.TYPE_CLIP -> "video"
    androidx.tvprovider.media.tv.TvContractCompat.PreviewProgramColumns.TYPE_GAME -> "game"
    androidx.tvprovider.media.tv.TvContractCompat.PreviewProgramColumns.TYPE_EVENT,
    androidx.tvprovider.media.tv.TvContractCompat.PreviewProgramColumns.TYPE_CHANNEL,
    androidx.tvprovider.media.tv.TvContractCompat.PreviewProgramColumns.TYPE_STATION,
    -> "live"
    else -> fallback
  }
}

internal fun localArtworkUri(uri: Uri?): String? = uri?.toString()?.takeUnless {
  it.startsWith("http://", ignoreCase = true) || it.startsWith("https://", ignoreCase = true)
}

internal fun playbackDetails(durationMs: Int, positionMs: Int): Triple<Float, Long?, Long?> {
  val validDuration = durationMs.takeIf { it > 0 }?.toLong()
  val validPosition = positionMs.takeIf { it >= 0 }?.toLong()
  val progress = if (validDuration != null && validPosition != null) {
    (validPosition.toFloat() / validDuration.toFloat()).coerceIn(0f, 1f)
  } else {
    0f
  }
  return Triple(progress, validDuration, validPosition)
}

internal fun remainingText(durationMs: Long?, positionMs: Long?): String {
  if (durationMs == null || positionMs == null) return ""
  val remainingMinutes = ((durationMs - positionMs).coerceAtLeast(0L) + 59_999L) / 60_000L
  return "${remainingMinutes}m left"
}
