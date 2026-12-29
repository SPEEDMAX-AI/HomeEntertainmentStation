package com.speedtv.launcher.runtime.data.config

data class ConfigDbSnapshot(
  val preferences: Map<String, String>,
  val orderedWidgetIds: List<String>,
  val layoutRevision: Long,
  val legacyMigrationVersion: Int?,
)

data class LayoutConflict(
  val actualRevision: Long,
) : Exception("Widget layout revision conflict (actual=$actualRevision)")

class ConfigDataException(message: String) : Exception(message)

object ConfigKeys {
  const val SELECTED_WALLPAPER = "selected_wallpaper_id"
  const val MIGRATION_VERSION = "datastore_migration_version"
  const val LAYOUT_REVISION = "widget_layout_revision"
  const val LEGACY_MIGRATION_VERSION = 1
}
