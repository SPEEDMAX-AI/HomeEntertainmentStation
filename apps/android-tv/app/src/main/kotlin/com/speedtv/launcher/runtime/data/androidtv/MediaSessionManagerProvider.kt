package com.speedtv.launcher.runtime.data.androidtv

import android.content.ComponentName
import android.content.Context
import android.media.MediaMetadata
import android.media.session.MediaController
import android.media.session.MediaSessionManager
import android.media.session.PlaybackState
import android.os.Handler
import android.os.Looper
import com.speedtv.launcher.LauncherNotificationListener
import com.speedtv.launcher.runtime.data.RuntimeDispatchers
import com.speedtv.launcher.runtime.domain.ActionResult
import com.speedtv.launcher.runtime.domain.AsyncValue
import com.speedtv.launcher.runtime.domain.ProviderDescriptor
import com.speedtv.launcher.runtime.domain.ProviderError
import com.speedtv.launcher.runtime.domain.ProviderErrorReason
import com.speedtv.launcher.runtime.domain.providers.MediaCommand
import com.speedtv.launcher.runtime.domain.providers.MediaSessionProvider
import com.speedtv.launcher.runtime.domain.providers.NowPlaying
import kotlinx.coroutines.channels.awaitClose
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.callbackFlow
import kotlinx.coroutines.launch

/**
 * Reads active media sessions only after the user grants Notification access
 * to [LauncherNotificationListener]. Some streaming apps intentionally publish
 * no media session; denial is reported as PERMISSION_DENIED.
 */
class MediaSessionManagerProvider(
  context: Context,
  private val dispatchers: RuntimeDispatchers = RuntimeDispatchers.Default,
  override val descriptor: ProviderDescriptor = ProviderDescriptor("media-session-manager", 20, "Now playing"),
  private val timeSource: () -> Long = System::currentTimeMillis,
) : MediaSessionProvider {
  private val appContext = context.applicationContext
  private val manager = appContext.getSystemService(MediaSessionManager::class.java)
  private val listenerComponent = ComponentName(appContext, LauncherNotificationListener::class.java)

  override fun observeNowPlaying(): Flow<AsyncValue<NowPlaying?>> = callbackFlow {
    val sessionManager = manager
    if (sessionManager == null) {
      trySend(AsyncValue.Failure(ProviderError(ProviderErrorReason.UNAVAILABLE, "MediaSessionManager unavailable")))
      awaitClose { }
      return@callbackFlow
    }
    fun refresh() {
      launch(dispatchers.io) {
        val result = try {
          AsyncValue.Success(readNowPlaying(sessionManager), descriptor.id, timeSource())
        } catch (_: SecurityException) {
          AsyncValue.Failure(ProviderError.permissionDenied("Notification access is not enabled"))
        } catch (_: Exception) {
          AsyncValue.Failure(ProviderError(ProviderErrorReason.UNKNOWN, "Media session read failed"))
        }
        trySend(result)
      }
    }
    val listener = MediaSessionManager.OnActiveSessionsChangedListener { refresh() }
    val registered = try {
      sessionManager.addOnActiveSessionsChangedListener(listener, listenerComponent, Handler(Looper.getMainLooper()))
      true
    } catch (_: SecurityException) {
      trySend(AsyncValue.Failure(ProviderError.permissionDenied("Notification access is not enabled")))
      false
    }
    if (registered) {
      trySend(AsyncValue.Loading())
      refresh()
    }
    awaitClose { if (registered) sessionManager.removeOnActiveSessionsChangedListener(listener) }
  }

  private fun readNowPlaying(sessionManager: MediaSessionManager): NowPlaying? {
    val controllers = sessionManager.getActiveSessions(listenerComponent)
    val controller = controllers.firstOrNull {
      it.playbackState?.state == PlaybackState.STATE_PLAYING
    } ?: controllers.firstOrNull { it.metadata != null } ?: return null
    return controller.toNowPlaying()
  }

  private fun MediaController.toNowPlaying(): NowPlaying? {
    val data = metadata ?: return null
    val title = data.getString(MediaMetadata.METADATA_KEY_TITLE)
      ?: data.getString(MediaMetadata.METADATA_KEY_DISPLAY_TITLE)
      ?: return null
    return NowPlaying(
      id = "${packageName}:$title",
      title = title,
      artist = data.getString(MediaMetadata.METADATA_KEY_ARTIST)
        ?: data.getString(MediaMetadata.METADATA_KEY_ALBUM_ARTIST),
      isPlaying = playbackState?.state == PlaybackState.STATE_PLAYING,
    )
  }

  override suspend fun dispatch(command: MediaCommand): ActionResult = try {
    val controllers = manager?.getActiveSessions(listenerComponent).orEmpty()
    val controller = controllers.firstOrNull { it.playbackState?.state == PlaybackState.STATE_PLAYING }
      ?: controllers.firstOrNull()
      ?: return ActionResult.Failure(ProviderError.unavailable("No active media session"))
    when (command) {
      MediaCommand.Play -> controller.transportControls.play()
      MediaCommand.Pause -> controller.transportControls.pause()
      MediaCommand.SkipNext -> controller.transportControls.skipToNext()
      MediaCommand.SkipPrevious -> controller.transportControls.skipToPrevious()
    }
    ActionResult.Success
  } catch (_: SecurityException) {
    ActionResult.Failure(ProviderError.permissionDenied("Notification access is not enabled"))
  } catch (_: Exception) {
    ActionResult.Failure(ProviderError(ProviderErrorReason.UNKNOWN, "Media session command failed"))
  }
}
