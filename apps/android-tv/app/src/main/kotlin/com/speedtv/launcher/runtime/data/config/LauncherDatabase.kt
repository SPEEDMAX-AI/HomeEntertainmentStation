package com.speedtv.launcher.runtime.data.config

import android.content.Context
import android.database.sqlite.SQLiteDatabase
import android.database.sqlite.SQLiteException
import android.database.sqlite.SQLiteOpenHelper

class LauncherDatabase(
  context: Context,
  name: String = DATABASE_NAME,
) : SQLiteOpenHelper(context.applicationContext, name, null, DATABASE_VERSION) {
  init {
    setWriteAheadLoggingEnabled(false)
  }

  override fun onConfigure(db: SQLiteDatabase) {
    super.onConfigure(db)
    db.setForeignKeyConstraintsEnabled(true)
    db.execSQL("PRAGMA synchronous = FULL")
  }

  override fun onCreate(db: SQLiteDatabase) = ConfigMigrations.create(db)

  override fun onUpgrade(db: SQLiteDatabase, oldVersion: Int, newVersion: Int) =
    ConfigMigrations.upgrade(db, oldVersion, newVersion)

  override fun onDowngrade(db: SQLiteDatabase, oldVersion: Int, newVersion: Int) {
    throw SQLiteException("Launcher database downgrade from $oldVersion to $newVersion is unsupported")
  }

  companion object {
    const val DATABASE_NAME = "speed_tv_launcher.db"
    const val DATABASE_VERSION = 1
  }
}
