package com.speedtv.launcher.runtime.data.config

import com.speedtv.launcher.data.LauncherPreferences
import com.speedtv.launcher.data.LauncherPreferencesStore
import com.speedtv.launcher.data.WallpaperId
import com.speedtv.launcher.data.WidgetId
import com.speedtv.launcher.runtime.domain.config.LauncherConfigStore

/** Temporary v1 compatibility facade. It owns no storage and never writes DataStore. */
class SqliteLauncherPreferencesStore(
  private val delegate: LauncherConfigStore,
) : LauncherPreferencesStore {
  override suspend fun read(): LauncherPreferences = delegate.read().let {
    LauncherPreferences(it.wallpaperId, it.orderedWidgetIds)
  }

  override suspend fun setWallpaper(id: WallpaperId) = delegate.setWallpaper(id)

  override suspend fun setEnabledWidgets(ids: List<WidgetId>) {
    delegate.replaceWidgetLayout(ids)
  }
}
