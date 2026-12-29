package com.speedtv.launcher.runtime.domain.providers

import com.speedtv.launcher.runtime.domain.ActionResult
import com.speedtv.launcher.runtime.domain.AsyncValue
import com.speedtv.launcher.runtime.domain.RuntimeProvider
import kotlinx.coroutines.flow.Flow

data class NowPlaying(
  val id: String,
  val title: String,
  val artist: String? = null,
  val isPlaying: Boolean = false,
)

sealed interface MediaCommand {
  data object Play : MediaCommand
  data object Pause : MediaCommand
  data object SkipNext : MediaCommand
  data object SkipPrevious : MediaCommand
}

/** Optional M2 seam. Production registration requires an explicit notification-listener grant. */
interface MediaSessionProvider : RuntimeProvider {
  fun observeNowPlaying(): Flow<AsyncValue<NowPlaying?>>
  suspend fun dispatch(command: MediaCommand): ActionResult
}
