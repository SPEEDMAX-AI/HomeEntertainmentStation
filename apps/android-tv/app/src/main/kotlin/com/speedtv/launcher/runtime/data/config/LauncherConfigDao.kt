package com.speedtv.launcher.runtime.data.config

import android.content.ContentValues
import android.database.sqlite.SQLiteDatabase
import android.database.sqlite.SQLiteOpenHelper
import com.speedtv.launcher.runtime.domain.model.WallpaperId

/** Blocking DAO. Call every method on RuntimeDispatchers.io through SqliteLauncherConfigStore. */
interface LauncherConfigDao {
  fun readSnapshot(): ConfigDbSnapshot
  fun putPreference(key: String, value: String, updatedAtMs: Long)
  fun replaceWidgetLayout(
    orderedWidgetIds: List<String>,
    expectedRevision: Long?,
    updatedAtMs: Long,
  ): Long
  fun applyLegacyMigration(
    wallpaperKey: String,
    orderedWidgetIds: List<String>,
    updatedAtMs: Long,
  ): ConfigDbSnapshot
  fun resetUserConfiguration(updatedAtMs: Long): ConfigDbSnapshot
}

class SQLiteLauncherConfigDao(
  private val database: SQLiteOpenHelper,
) : LauncherConfigDao {
  override fun readSnapshot(): ConfigDbSnapshot = readSnapshot(database.readableDatabase)

  override fun putPreference(key: String, value: String, updatedAtMs: Long) {
    require(key.isNotBlank()) { "Preference key must not be blank" }
    val db = database.writableDatabase
    db.insertWithOnConflict("preferences", null, preferenceValues(key, value, updatedAtMs), SQLiteDatabase.CONFLICT_REPLACE)
  }

  override fun replaceWidgetLayout(
    orderedWidgetIds: List<String>,
    expectedRevision: Long?,
    updatedAtMs: Long,
  ): Long {
    ConfigSanitizer.requireValidKeys(orderedWidgetIds)
    require(expectedRevision == null || expectedRevision >= 0L) { "Revision must not be negative" }
    val db = database.writableDatabase
    db.beginTransaction()
    try {
      val currentRevision = metadata(db, ConfigKeys.LAYOUT_REVISION)?.toLongOrNull()?.takeIf { it >= 0L } ?: 0L
      if (expectedRevision != null && currentRevision != expectedRevision) {
        throw LayoutConflict(currentRevision)
      }
      replaceRows(db, orderedWidgetIds, updatedAtMs)
      val newRevision = increment(currentRevision)
      putMetadata(db, ConfigKeys.LAYOUT_REVISION, newRevision.toString())
      db.setTransactionSuccessful()
      return newRevision
    } finally {
      db.endTransaction()
    }
  }

  override fun applyLegacyMigration(
    wallpaperKey: String,
    orderedWidgetIds: List<String>,
    updatedAtMs: Long,
  ): ConfigDbSnapshot {
    require(WallpaperId.entries.any { it.storageKey == wallpaperKey }) { "Unknown wallpaper ID" }
    ConfigSanitizer.requireValidKeys(orderedWidgetIds)
    val db = database.writableDatabase
    db.beginTransaction()
    try {
      if (metadata(db, ConfigKeys.MIGRATION_VERSION) != null) {
        db.setTransactionSuccessful()
        return readSnapshot(db)
      }
      db.insertWithOnConflict(
        "preferences",
        null,
        preferenceValues(ConfigKeys.SELECTED_WALLPAPER, wallpaperKey, updatedAtMs),
        SQLiteDatabase.CONFLICT_REPLACE,
      )
      replaceRows(db, orderedWidgetIds, updatedAtMs)
      putMetadata(db, ConfigKeys.LAYOUT_REVISION, "0")
      putMetadata(db, ConfigKeys.MIGRATION_VERSION, ConfigKeys.LEGACY_MIGRATION_VERSION.toString())
      val snapshot = readSnapshot(db)
      db.setTransactionSuccessful()
      return snapshot
    } finally {
      db.endTransaction()
    }
  }

  override fun resetUserConfiguration(updatedAtMs: Long): ConfigDbSnapshot {
    val db = database.writableDatabase
    db.beginTransaction()
    try {
      val currentRevision = metadata(db, ConfigKeys.LAYOUT_REVISION)?.toLongOrNull()?.takeIf { it >= 0L } ?: 0L
      db.delete("preferences", null, null)
      db.delete("widget_layout", null, null)
      db.insertWithOnConflict(
        "preferences",
        null,
        preferenceValues(ConfigKeys.SELECTED_WALLPAPER, WallpaperId.SPECTRUM.storageKey, updatedAtMs),
        SQLiteDatabase.CONFLICT_REPLACE,
      )
      putMetadata(db, ConfigKeys.LAYOUT_REVISION, increment(currentRevision).toString())
      putMetadata(db, ConfigKeys.MIGRATION_VERSION, ConfigKeys.LEGACY_MIGRATION_VERSION.toString())
      val snapshot = readSnapshot(db)
      db.setTransactionSuccessful()
      return snapshot
    } finally {
      db.endTransaction()
    }
  }

  fun close() = database.close()

  private fun readSnapshot(db: SQLiteDatabase): ConfigDbSnapshot {
    val preferences = mutableMapOf<String, String>()
    db.query("preferences", arrayOf("key", "value"), null, null, null, null, null).use { cursor ->
      while (cursor.moveToNext()) preferences[cursor.getString(0)] = cursor.getString(1)
    }
    val orderedIds = mutableListOf<String>()
    db.query(
      "widget_layout",
      arrayOf("widget_id", "position"),
      null,
      null,
      null,
      null,
      "position ASC",
    ).use { cursor ->
      while (cursor.moveToNext()) {
        val position = cursor.getLong(1)
        if (position != orderedIds.size.toLong()) {
          throw ConfigDataException("Widget layout positions are not contiguous")
        }
        orderedIds += cursor.getString(0)
      }
    }
    if (orderedIds.toSet().size != orderedIds.size) throw ConfigDataException("Widget layout IDs are duplicated")
    val migration = metadata(db, ConfigKeys.MIGRATION_VERSION)?.toIntOrNull()
    val revision = metadata(db, ConfigKeys.LAYOUT_REVISION)?.toLongOrNull()?.takeIf { it >= 0L } ?: 0L
    return ConfigDbSnapshot(preferences, orderedIds, revision, migration)
  }

  private fun replaceRows(db: SQLiteDatabase, orderedWidgetIds: List<String>, updatedAtMs: Long) {
    db.delete("widget_layout", null, null)
    orderedWidgetIds.forEachIndexed { position, id ->
      val values = ContentValues().apply {
        put("widget_id", id)
        put("position", position)
        put("updated_at_ms", updatedAtMs)
      }
      val result = db.insertOrThrow("widget_layout", null, values)
      check(result != -1L) { "Could not insert widget layout row" }
    }
  }

  private fun preferenceValues(key: String, value: String, updatedAtMs: Long) = ContentValues().apply {
    put("key", key)
    put("value", value)
    put("updated_at_ms", updatedAtMs)
  }

  private fun metadata(db: SQLiteDatabase, key: String): String? = db.query(
    "launcher_metadata",
    arrayOf("value"),
    "key = ?",
    arrayOf(key),
    null,
    null,
    null,
    "1",
  ).use { cursor -> if (cursor.moveToFirst()) cursor.getString(0) else null }

  private fun putMetadata(db: SQLiteDatabase, key: String, value: String) {
    val values = ContentValues().apply {
      put("key", key)
      put("value", value)
    }
    db.insertWithOnConflict("launcher_metadata", null, values, SQLiteDatabase.CONFLICT_REPLACE)
  }

  private fun increment(revision: Long): Long {
    check(revision < Long.MAX_VALUE) { "Widget layout revision overflow" }
    return revision + 1L
  }
}
