package com.speedtv.launcher.runtime.domain.config

import com.speedtv.launcher.runtime.domain.model.WallpaperId
import com.speedtv.launcher.runtime.domain.model.WidgetId
import kotlinx.coroutines.flow.Flow

data class LauncherConfiguration(
  val wallpaperId: WallpaperId,
  val orderedWidgetIds: List<WidgetId>,
  val layoutRevision: Long,
)

interface LauncherConfigStore {
  suspend fun read(): LauncherConfiguration
  fun observe(): Flow<LauncherConfiguration>
  suspend fun setWallpaper(id: WallpaperId)
  suspend fun replaceWidgetLayout(
    orderedIds: List<WidgetId>,
    expectedRevision: Long? = null,
  ): Long
  suspend fun resetUserConfiguration(): LauncherConfiguration
}
