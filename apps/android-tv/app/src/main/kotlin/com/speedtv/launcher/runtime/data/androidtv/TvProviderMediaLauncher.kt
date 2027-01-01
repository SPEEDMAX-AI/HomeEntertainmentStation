package com.speedtv.launcher.runtime.data.androidtv

import android.content.Context
import android.content.Intent
import com.speedtv.launcher.runtime.data.RuntimeDispatchers
import com.speedtv.launcher.runtime.data.watchingapi.D1ErrorCode
import com.speedtv.launcher.runtime.domain.ActionResult
import com.speedtv.launcher.runtime.domain.ProviderError
import com.speedtv.launcher.runtime.domain.ProviderErrorReason
import com.speedtv.launcher.runtime.domain.model.MediaItem
import com.speedtv.launcher.runtime.domain.providers.MediaLauncher
import com.speedtv.launcher.runtime.domain.toProviderError
import java.net.URISyntaxException
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.withContext

class TvProviderMediaLauncher(
  context: Context,
  private val dispatchers: RuntimeDispatchers = RuntimeDispatchers.Default,
) : MediaLauncher {
  private val appContext = context.applicationContext

  override suspend fun open(media: MediaItem): ActionResult = withContext(dispatchers.io) {
    media.previewVideoUri?.takeIf { it.isNotBlank() }?.let { previewUri ->
      return@withContext try {
        val preview = Intent(appContext, com.speedtv.launcher.PreviewVideoActivity::class.java)
          .putExtra(com.speedtv.launcher.PreviewVideoActivity.EXTRA_VIDEO_URI, previewUri)
          .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        appContext.startActivity(preview)
        ActionResult.Success
      } catch (error: Exception) {
        ActionResult.Failure(error.toProviderError())
      }
    }
    val uri = media.playbackIntentUri ?: return@withContext unavailable("Media has no playback intent")
    try {
      val intent = Intent.parseUri(uri, Intent.URI_INTENT_SCHEME)
      when (val started = startResolvedIntent(appContext, intent)) {
        IntentStartResult.Started -> ActionResult.Success
        is IntentStartResult.Failure ->
          unavailable(if (started.code == D1ErrorCode.INTENT_UNRESOLVED) "Media playback intent cannot be resolved" else started.message)
      }
    } catch (cancellation: CancellationException) {
      throw cancellation
    } catch (_: URISyntaxException) {
      unavailable("Media playback intent is malformed")
    } catch (error: Exception) {
      ActionResult.Failure(error.toProviderError())
    }
  }

  private fun unavailable(diagnostic: String) = ActionResult.Failure(
    ProviderError(ProviderErrorReason.UNAVAILABLE, diagnostic),
  )
}
