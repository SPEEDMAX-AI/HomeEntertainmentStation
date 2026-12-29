package com.speedtv.launcher.runtime.data.config

import android.util.Log
import com.speedtv.launcher.runtime.domain.model.WallpaperId
import kotlinx.coroutines.CancellationException

class LauncherConfigMigrator(
  private val dao: LauncherConfigDao,
  private val legacyReader: LegacyConfigReader,
  private val timeSource: () -> Long = System::currentTimeMillis,
) {
  /** Called on IO while the store write mutex is held. */
  suspend fun migrateIfNeeded(): ConfigDbSnapshot {
    val current = dao.readSnapshot()
    if (current.legacyMigrationVersion != null) return current

    val legacy = try {
      legacyReader.read()
    } catch (cancellation: CancellationException) {
      throw cancellation
    } catch (error: Exception) {
      Log.w(TAG, "Legacy configuration import failed; committing safe defaults", error)
      null
    }
    val wallpaper = ConfigSanitizer.wallpaper(legacy?.wallpaperKey)
    val widgets = ConfigSanitizer.legacyWidgetKeys(legacy?.orderedWidgetKeys)
    return dao.applyLegacyMigration(
      wallpaperKey = wallpaper.storageKey.takeIf { legacy != null } ?: WallpaperId.SPECTRUM.storageKey,
      orderedWidgetIds = widgets,
      updatedAtMs = timeSource(),
    )
  }

  private companion object {
    const val TAG = "SpeedTV"
  }
}
