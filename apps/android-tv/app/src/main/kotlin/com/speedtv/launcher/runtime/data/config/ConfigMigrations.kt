package com.speedtv.launcher.runtime.data.config

import android.database.sqlite.SQLiteDatabase
import com.speedtv.launcher.runtime.domain.model.WallpaperId

internal object ConfigMigrations {
  fun create(db: SQLiteDatabase) {
    db.execSQL(
      """
      CREATE TABLE preferences (
        key TEXT PRIMARY KEY NOT NULL,
        value TEXT NOT NULL,
        updated_at_ms INTEGER NOT NULL
      )
      """.trimIndent(),
    )
    db.execSQL(
      """
      CREATE TABLE widget_layout (
        widget_id TEXT PRIMARY KEY NOT NULL,
        position INTEGER NOT NULL UNIQUE CHECK (position >= 0),
        updated_at_ms INTEGER NOT NULL
      )
      """.trimIndent(),
    )
    db.execSQL(
      """
      CREATE TABLE launcher_metadata (
        key TEXT PRIMARY KEY NOT NULL,
        value TEXT NOT NULL
      )
      """.trimIndent(),
    )
    db.execSQL(
      "INSERT INTO preferences(key, value, updated_at_ms) VALUES(?, ?, 0)",
      arrayOf(ConfigKeys.SELECTED_WALLPAPER, WallpaperId.SPECTRUM.storageKey),
    )
    db.execSQL(
      "INSERT INTO launcher_metadata(key, value) VALUES(?, '0')",
      arrayOf(ConfigKeys.LAYOUT_REVISION),
    )
  }

  fun upgrade(db: SQLiteDatabase, oldVersion: Int, newVersion: Int) {
    var version = oldVersion
    while (version < newVersion) {
      when (version) {
        else -> throw IllegalStateException("No launcher database migration from version $version")
      }
    }
  }
}
