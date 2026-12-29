package com.speedtv.launcher.runtime.data.androidtv

import android.content.ActivityNotFoundException
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import com.speedtv.launcher.runtime.data.RuntimeDispatchers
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
      val resolved = if (Build.VERSION.SDK_INT >= 33) {
        appContext.packageManager.resolveActivity(
          intent,
          PackageManager.ResolveInfoFlags.of(PackageManager.MATCH_DEFAULT_ONLY.toLong()),
        )
      } else {
        @Suppress("DEPRECATION") appContext.packageManager.resolveActivity(intent, PackageManager.MATCH_DEFAULT_ONLY)
      } ?: return@withContext unavailable("Media playback intent cannot be resolved")

      if (intent.component == null) {
        val activity = resolved.activityInfo ?: return@withContext unavailable("Media playback activity is unavailable")
        intent.component = ComponentName(activity.packageName, activity.name)
      }
      intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
      appContext.startActivity(intent)
      ActionResult.Success
    } catch (cancellation: CancellationException) {
      throw cancellation
    } catch (_: URISyntaxException) {
      unavailable("Media playback intent is malformed")
    } catch (_: ActivityNotFoundException) {
      unavailable("Media playback activity is unavailable")
    } catch (error: Exception) {
      ActionResult.Failure(error.toProviderError())
    }
  }

  private fun unavailable(diagnostic: String) = ActionResult.Failure(
    ProviderError(ProviderErrorReason.UNAVAILABLE, diagnostic),
  )
}
