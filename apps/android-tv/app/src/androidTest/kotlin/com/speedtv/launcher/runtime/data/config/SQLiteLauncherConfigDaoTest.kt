package com.speedtv.launcher.runtime.data.config

import android.content.ContentValues
import android.content.Context
import android.database.sqlite.SQLiteException
import androidx.test.core.app.ApplicationProvider
import com.speedtv.launcher.runtime.domain.model.WallpaperId
import com.speedtv.launcher.runtime.domain.model.WidgetId
import java.util.UUID
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test

class SQLiteLauncherConfigDaoTest {
  private lateinit var context: Context
  private lateinit var databaseName: String
  private lateinit var database: LauncherDatabase
  private lateinit var dao: SQLiteLauncherConfigDao

  @Before
  fun setUp() {
    context = ApplicationProvider.getApplicationContext()
    databaseName = "qa-config-${UUID.randomUUID()}.db"
    openDatabase()
  }

  @After
  fun tearDown() {
    dao.close()
    context.deleteDatabase(databaseName)
  }

  private fun openDatabase() {
    database = LauncherDatabase(context, databaseName)
    dao = SQLiteLauncherConfigDao(database)
    database.writableDatabase
  }

  private fun reopenDatabase() {
    dao.close()
    openDatabase()
  }

  private fun migrate(
    widgets: List<WidgetId> = listOf(WidgetId.WEATHER, WidgetId.PHOTO_GALLERY, WidgetId.MINI_CLOCK),
    wallpaper: WallpaperId = WallpaperId.QUINTET,
  ): ConfigDbSnapshot = dao.applyLegacyMigration(
    wallpaperKey = wallpaper.storageKey,
    orderedWidgetIds = widgets.map { it.storageKey },
    updatedAtMs = 100L,
  )

  private fun keys(ids: List<WidgetId>) = ids.map { it.storageKey }

  @Test
  fun fresh_database_has_exact_schema_defaults_and_safe_journal_configuration() {
    val snapshot = dao.readSnapshot()
    assertEquals(WallpaperId.SPECTRUM.storageKey, snapshot.preferences[ConfigKeys.SELECTED_WALLPAPER])
    assertEquals(emptyList<String>(), snapshot.orderedWidgetIds)
    assertEquals(0L, snapshot.layoutRevision)
    assertNull(snapshot.legacyMigrationVersion)

    val tables = mutableSetOf<String>()
    database.readableDatabase.rawQuery(
      "SELECT name FROM sqlite_master WHERE type = 'table'",
      null,
    ).use { cursor ->
      while (cursor.moveToNext()) tables += cursor.getString(0)
    }
    assertTrue(tables.containsAll(setOf("preferences", "widget_layout", "launcher_metadata")))

    database.readableDatabase.rawQuery("PRAGMA foreign_keys", null).use { cursor ->
      assertTrue(cursor.moveToFirst())
      assertEquals(1, cursor.getInt(0))
    }
    database.readableDatabase.rawQuery("PRAGMA journal_mode", null).use { cursor ->
      assertTrue(cursor.moveToFirst())
      assertFalse("WAL must remain disabled", cursor.getString(0).equals("wal", ignoreCase = true))
    }
  }

  @Test
  fun replacement_preserves_exact_order_contiguous_positions_and_monotonic_revision() {
    val original = listOf(WidgetId.WEATHER, WidgetId.PHOTO_GALLERY, WidgetId.MINI_CLOCK)
    migrate(original)

    val replacement = listOf(WidgetId.MINI_CLOCK, WidgetId.WEATHER, WidgetId.PHOTO_GALLERY)
    val revision = dao.replaceWidgetLayout(keys(replacement), expectedRevision = 0L, updatedAtMs = 200L)
    assertEquals(1L, revision)

    val snapshot = dao.readSnapshot()
    assertEquals(keys(replacement), snapshot.orderedWidgetIds)
    assertEquals(1L, snapshot.layoutRevision)
    assertEquals(WallpaperId.QUINTET.storageKey, snapshot.preferences[ConfigKeys.SELECTED_WALLPAPER])
    database.readableDatabase.query(
      "widget_layout",
      arrayOf("position"),
      null,
      null,
      null,
      null,
      "position ASC",
    ).use { cursor ->
      var index = 0
      while (cursor.moveToNext()) {
        assertEquals(index.toLong(), cursor.getLong(0))
        index++
      }
      assertEquals(replacement.size, index)
    }
  }

  @Test
  fun wallpaper_and_layout_writes_are_independent_in_both_directions() {
    migrate(listOf(WidgetId.WEATHER, WidgetId.GROK), WallpaperId.SPECTRUM)
    dao.putPreference(ConfigKeys.SELECTED_WALLPAPER, WallpaperId.GRAPHITE.storageKey, 200L)
    assertEquals(keys(listOf(WidgetId.WEATHER, WidgetId.GROK)), dao.readSnapshot().orderedWidgetIds)

    dao.replaceWidgetLayout(keys(listOf(WidgetId.GROK, WidgetId.WEATHER)), 0L, 300L)
    val snapshot = dao.readSnapshot()
    assertEquals(WallpaperId.GRAPHITE.storageKey, snapshot.preferences[ConfigKeys.SELECTED_WALLPAPER])
    assertEquals(keys(listOf(WidgetId.GROK, WidgetId.WEATHER)), snapshot.orderedWidgetIds)
  }

  @Test
  fun stale_revision_and_invalid_ids_leave_original_snapshot_untouched() {
    val original = listOf(WidgetId.WEATHER, WidgetId.PHOTO_GALLERY, WidgetId.MINI_CLOCK)
    migrate(original)

    val conflict = assertThrows(LayoutConflict::class.java) {
      dao.replaceWidgetLayout(keys(original.reversed()), expectedRevision = 9L, updatedAtMs = 200L)
    }
    assertEquals(0L, conflict.actualRevision)
    assertThrows(IllegalArgumentException::class.java) {
      dao.replaceWidgetLayout(listOf(WidgetId.WEATHER.storageKey, WidgetId.WEATHER.storageKey), 0L, 200L)
    }
    assertThrows(IllegalArgumentException::class.java) {
      dao.replaceWidgetLayout(listOf("unknown-widget"), 0L, 200L)
    }

    val snapshot = dao.readSnapshot()
    assertEquals(keys(original), snapshot.orderedWidgetIds)
    assertEquals(0L, snapshot.layoutRevision)
  }

  @Test
  fun delete_insert_and_metadata_failures_roll_back_complete_old_layout() {
    val original = listOf(WidgetId.WEATHER, WidgetId.MINI_CLOCK)
    migrate(original)
    val replacement = keys(listOf(WidgetId.PHOTO_GALLERY, WidgetId.WEATHER, WidgetId.GROK))
    val triggers = listOf(
      """CREATE TRIGGER qa_fail_delete BEFORE DELETE ON widget_layout
        BEGIN SELECT RAISE(ABORT, 'qa delete failure'); END""",
      """CREATE TRIGGER qa_fail_insert BEFORE INSERT ON widget_layout
        WHEN NEW.widget_id = 'widget-gallery'
        BEGIN SELECT RAISE(ABORT, 'qa insert failure'); END""",
      """CREATE TRIGGER qa_fail_metadata BEFORE INSERT ON launcher_metadata
        WHEN NEW.key = 'widget_layout_revision' AND NEW.value = '1'
        BEGIN SELECT RAISE(ABORT, 'qa metadata failure'); END""",
    )

    triggers.forEachIndexed { index, trigger ->
      database.writableDatabase.execSQL(trigger)
      assertThrows("Injected failure $index must abort replacement", SQLiteException::class.java) {
        dao.replaceWidgetLayout(replacement, expectedRevision = 0L, updatedAtMs = 200L + index)
      }
      val snapshot = dao.readSnapshot()
      assertEquals("Order after rollback $index", keys(original), snapshot.orderedWidgetIds)
      assertEquals("Revision after rollback $index", 0L, snapshot.layoutRevision)
      database.writableDatabase.execSQL("DROP TRIGGER IF EXISTS qa_fail_delete")
      database.writableDatabase.execSQL("DROP TRIGGER IF EXISTS qa_fail_insert")
      database.writableDatabase.execSQL("DROP TRIGGER IF EXISTS qa_fail_metadata")
    }

    assertEquals(1L, dao.replaceWidgetLayout(replacement, 0L, 300L))
    assertEquals(replacement, dao.readSnapshot().orderedWidgetIds)
  }

  @Test
  fun committed_layout_wallpaper_revision_and_marker_survive_helper_reopen() {
    migrate(listOf(WidgetId.WEATHER, WidgetId.MINI_CLOCK), WallpaperId.QUINTET)
    val expected = listOf(WidgetId.PHOTO_GALLERY, WidgetId.WEATHER, WidgetId.MINI_MUSIC)
    dao.replaceWidgetLayout(keys(expected), 0L, 200L)
    dao.putPreference(ConfigKeys.SELECTED_WALLPAPER, WallpaperId.GRAPHITE.storageKey, 201L)

    reopenDatabase()
    val snapshot = dao.readSnapshot()
    assertEquals(keys(expected), snapshot.orderedWidgetIds)
    assertEquals(WallpaperId.GRAPHITE.storageKey, snapshot.preferences[ConfigKeys.SELECTED_WALLPAPER])
    assertEquals(1L, snapshot.layoutRevision)
    assertEquals(1, snapshot.legacyMigrationVersion)
  }

  @Test
  fun migration_is_one_time_and_reset_cannot_resurrect_legacy_values() {
    migrate(listOf(WidgetId.WEATHER, WidgetId.PHOTO_GALLERY), WallpaperId.QUINTET)
    val ignored = dao.applyLegacyMigration(
      wallpaperKey = WallpaperId.DUO.storageKey,
      orderedWidgetIds = keys(listOf(WidgetId.GROK)),
      updatedAtMs = 200L,
    )
    assertEquals(WallpaperId.QUINTET.storageKey, ignored.preferences[ConfigKeys.SELECTED_WALLPAPER])
    assertEquals(keys(listOf(WidgetId.WEATHER, WidgetId.PHOTO_GALLERY)), ignored.orderedWidgetIds)

    dao.replaceWidgetLayout(keys(listOf(WidgetId.GROK)), 0L, 300L)
    val reset = dao.resetUserConfiguration(400L)
    assertEquals(WallpaperId.SPECTRUM.storageKey, reset.preferences[ConfigKeys.SELECTED_WALLPAPER])
    assertEquals(emptyList<String>(), reset.orderedWidgetIds)
    assertEquals(2L, reset.layoutRevision)
    assertEquals(1, reset.legacyMigrationVersion)

    val afterReset = dao.applyLegacyMigration(WallpaperId.DUO.storageKey, keys(listOf(WidgetId.GROK)), 500L)
    assertEquals(WallpaperId.SPECTRUM.storageKey, afterReset.preferences[ConfigKeys.SELECTED_WALLPAPER])
    assertEquals(emptyList<String>(), afterReset.orderedWidgetIds)
    assertEquals(2L, afterReset.layoutRevision)
  }

  @Test
  fun non_contiguous_or_corrupt_layout_is_rejected_instead_of_returning_partial_state() {
    migrate(emptyList())
    database.writableDatabase.insertOrThrow(
      "widget_layout",
      null,
      ContentValues().apply {
        put("widget_id", WidgetId.WEATHER.storageKey)
        put("position", 1)
        put("updated_at_ms", 200L)
      },
    )

    assertThrows(ConfigDataException::class.java) { dao.readSnapshot() }
  }

  @Test
  fun physically_corrupted_database_recovers_to_a_usable_fresh_schema() {
    migrate(listOf(WidgetId.WEATHER, WidgetId.PHOTO_GALLERY), WallpaperId.QUINTET)
    val file = context.getDatabasePath(databaseName)
    dao.close()
    file.writeBytes("QA not a sqlite database".toByteArray())

    openDatabase()
    val recovered = dao.readSnapshot()
    assertEquals(WallpaperId.SPECTRUM.storageKey, recovered.preferences[ConfigKeys.SELECTED_WALLPAPER])
    assertEquals(emptyList<String>(), recovered.orderedWidgetIds)
    assertEquals(0L, recovered.layoutRevision)

    val expected = listOf(WidgetId.GROK, WidgetId.MINI_CLOCK)
    dao.applyLegacyMigration(WallpaperId.GRAPHITE.storageKey, keys(expected), 200L)
    assertEquals(keys(expected), dao.readSnapshot().orderedWidgetIds)
    assertEquals(WallpaperId.GRAPHITE.storageKey, dao.readSnapshot().preferences[ConfigKeys.SELECTED_WALLPAPER])
  }

  @Test
  fun schema_rejects_duplicate_positions_and_negative_positions() {
    migrate(listOf(WidgetId.WEATHER, WidgetId.MINI_CLOCK))
    assertThrows(SQLiteException::class.java) {
      database.writableDatabase.insertOrThrow(
        "widget_layout",
        null,
        ContentValues().apply {
          put("widget_id", WidgetId.GROK.storageKey)
          put("position", 1)
          put("updated_at_ms", 200L)
        },
      )
    }
    assertThrows(SQLiteException::class.java) {
      database.writableDatabase.insertOrThrow(
        "widget_layout",
        null,
        ContentValues().apply {
          put("widget_id", WidgetId.GROK.storageKey)
          put("position", -1)
          put("updated_at_ms", 200L)
        },
      )
    }
    assertEquals(keys(listOf(WidgetId.WEATHER, WidgetId.MINI_CLOCK)), dao.readSnapshot().orderedWidgetIds)
  }
}
