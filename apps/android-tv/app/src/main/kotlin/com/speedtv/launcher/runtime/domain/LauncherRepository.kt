package com.speedtv.launcher.runtime.domain

import com.speedtv.launcher.runtime.domain.model.InputSource
import com.speedtv.launcher.runtime.domain.model.LauncherApp
import com.speedtv.launcher.runtime.domain.model.MediaItem
import com.speedtv.launcher.runtime.domain.model.WidgetId
import com.speedtv.launcher.runtime.domain.providers.NowPlaying
import kotlinx.coroutines.flow.Flow

data class LauncherSnapshot(
  val apps: AsyncValue<List<LauncherApp>> = AsyncValue.NotLoaded,
  val inputs: AsyncValue<List<InputSource>> = AsyncValue.NotLoaded,
  val continueWatching: AsyncValue<List<MediaItem>> = AsyncValue.NotLoaded,
  val recommendations: AsyncValue<List<MediaItem>> = AsyncValue.NotLoaded,
  val nowPlaying: AsyncValue<NowPlaying?> = AsyncValue.NotLoaded,
)

interface LauncherRepository {
  fun observeSnapshot(): Flow<LauncherSnapshot>
  fun observeWidgetLayout(): Flow<AsyncValue<WidgetLayout>>
  fun layoutCapabilities(): Flow<WidgetLayoutCapabilities>
  suspend fun replaceWidgetLayout(
    orderedIds: List<WidgetId>,
    expectedRevision: Long?,
  ): LayoutWriteResult
  suspend fun launchApp(id: String): ActionResult
  suspend fun openMedia(item: MediaItem): ActionResult
  suspend fun selectInput(id: String): ActionResult
}
