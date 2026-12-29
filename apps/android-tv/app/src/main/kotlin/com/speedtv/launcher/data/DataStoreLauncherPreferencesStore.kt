package com.speedtv.launcher.data

import android.content.Context
import android.util.Log
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.stringPreferencesKey
import androidx.datastore.preferences.preferencesDataStore
import kotlinx.coroutines.flow.first

private val Context.launcherDataStore by preferencesDataStore(name = "launcher_preferences")
private val selectedWallpaperKey = stringPreferencesKey("selected_wallpaper_id")
private val enabledWidgetsKey = stringPreferencesKey("enabled_widget_ids_ordered")

class DataStoreLauncherPreferencesStore(
  private val context: Context,
) : LauncherPreferencesStore {
  override suspend fun read(): LauncherPreferences {
    val preferences = try {
      context.launcherDataStore.data.first()
    } catch (error: Exception) {
      Log.w("SpeedTV", "Could not read launcher preferences; using defaults", error)
      null
    }
    val wallpaper = WallpaperId.entries.firstOrNull {
      it.storageKey == preferences?.get(selectedWallpaperKey)
    } ?: WallpaperId.SPECTRUM
    return LauncherPreferences(
      wallpaperId = wallpaper,
      enabledWidgetIds = decodeEnabledWidgetIds(preferences?.get(enabledWidgetsKey)),
    )
  }

  override suspend fun setWallpaper(id: WallpaperId) {
    context.launcherDataStore.edit { it[selectedWallpaperKey] = id.storageKey }
  }

  override suspend fun setEnabledWidgets(ids: List<WidgetId>) {
    context.launcherDataStore.edit {
      it[enabledWidgetsKey] = ids.distinct().joinToString(",") { widget -> widget.storageKey }
    }
  }
}

internal fun decodeEnabledWidgetIds(raw: String?): List<WidgetId> = raw
  .orEmpty()
  .split(',')
  .mapNotNull { key -> WidgetId.entries.firstOrNull { it.storageKey == key } }
  .distinct()
