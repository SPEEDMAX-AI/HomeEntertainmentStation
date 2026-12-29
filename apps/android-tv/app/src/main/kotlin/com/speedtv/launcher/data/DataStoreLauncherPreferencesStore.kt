package com.speedtv.launcher.data

import com.speedtv.launcher.runtime.domain.model.WidgetId

/**
 * Retained only for source/binary test compatibility with the v1 codec.
 * Runtime reads use DataStoreLegacyConfigReader; no DataStore writer remains.
 */
@Deprecated("SQLite is the only runtime configuration store", level = DeprecationLevel.ERROR)
class DataStoreLauncherPreferencesStore private constructor() {
  init {
    error("DataStoreLauncherPreferencesStore has been replaced by RuntimeGraph")
  }
}

internal fun decodeEnabledWidgetIds(raw: String?): List<WidgetId> = raw
  .orEmpty()
  .split(',')
  .mapNotNull { key -> WidgetId.entries.firstOrNull { it.storageKey == key } }
  .distinct()
