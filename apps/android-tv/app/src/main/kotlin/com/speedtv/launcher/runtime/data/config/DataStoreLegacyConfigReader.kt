package com.speedtv.launcher.runtime.data.config

import android.content.Context
import androidx.datastore.preferences.core.stringPreferencesKey
import androidx.datastore.preferences.preferencesDataStore
import kotlinx.coroutines.flow.first

private val Context.legacyLauncherDataStore by preferencesDataStore(name = "launcher_preferences")
private val legacyWallpaperKey = stringPreferencesKey("selected_wallpaper_id")
private val legacyWidgetsKey = stringPreferencesKey("enabled_widget_ids_ordered")

data class LegacyConfigSnapshot(
  val wallpaperKey: String?,
  val orderedWidgetKeys: String?,
)

fun interface LegacyConfigReader {
  suspend fun read(): LegacyConfigSnapshot
}

/** Sole legacy DataStore read path. This type deliberately exposes no edit/write operation. */
class DataStoreLegacyConfigReader(
  private val context: Context,
) : LegacyConfigReader {
  override suspend fun read(): LegacyConfigSnapshot {
    val preferences = context.applicationContext.legacyLauncherDataStore.data.first()
    return LegacyConfigSnapshot(
      wallpaperKey = preferences[legacyWallpaperKey],
      orderedWidgetKeys = preferences[legacyWidgetsKey],
    )
  }
}
