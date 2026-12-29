package com.speedtv.launcher.data

interface LauncherPreferencesStore {
  suspend fun read(): LauncherPreferences
  suspend fun setWallpaper(id: WallpaperId)
  suspend fun setEnabledWidgets(ids: List<WidgetId>)
}
