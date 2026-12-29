package com.speedtv.launcher.runtime.data.config

import android.content.Context
import android.os.Looper
import androidx.datastore.preferences.core.Preferences
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.stringPreferencesKey
import androidx.datastore.preferences.preferencesDataStoreFile
import androidx.datastore.preferences.core.PreferenceDataStoreFactory
import androidx.test.core.app.ApplicationProvider
import com.speedtv.launcher.runtime.data.RuntimeDispatchers
import com.speedtv.launcher.runtime.domain.AsyncValue
import com.speedtv.launcher.runtime.domain.LayoutWriteResult
import com.speedtv.launcher.runtime.domain.ProviderErrorReason
import com.speedtv.launcher.runtime.domain.WidgetLayout
import com.speedtv.launcher.runtime.domain.config.LauncherConfiguration
import com.speedtv.launcher.runtime.domain.model.WallpaperId
import com.speedtv.launcher.runtime.domain.model.WidgetId
import java.io.File
import java.util.UUID
import java.util.concurrent.atomic.AtomicBoolean
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.async
import kotlinx.coroutines.cancel
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.take
import kotlinx.coroutines.flow.toList
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Before
import org.junit.Test

class SqliteLauncherConfigStoreTest {
  private val wallpaperKey = stringPreferencesKey("selected_wallpaper_id")
  private val widgetsKey = stringPreferencesKey("enabled_widget_ids_ordered")
  private lateinit var context: Context
  private lateinit var databaseName: String
  private lateinit var legacyFile: File
  private lateinit var dataStoreScope: CoroutineScope
  private lateinit var dataStore: androidx.datastore.core.DataStore<Preferences>
  private lateinit var store: SqliteLauncherConfigStore
  private var reads = 0

  private val legacyReader = LegacyConfigReader {
    reads++
    val values = dataStore.data.first()
    LegacyConfigSnapshot(values[wallpaperKey], values[widgetsKey])
  }

  @Before
  fun setUp() {
    context = ApplicationProvider.getApplicationContext()
    val suffix = UUID.randomUUID().toString()
    databaseName = "qa-store-$suffix.db"
    legacyFile = context.preferencesDataStoreFile("qa-legacy-$suffix")
    dataStoreScope = CoroutineScope(SupervisorJob() + Dispatchers.IO)
    dataStore = PreferenceDataStoreFactory.create(scope = dataStoreScope) { legacyFile }
    store = newStore()
  }

  @After
  fun tearDown() {
    store.close()
    dataStoreScope.cancel()
    context.deleteDatabase(databaseName)
    legacyFile.delete()
  }

  private fun newStore(
    reader: LegacyConfigReader = legacyReader,
    dao: LauncherConfigDao? = null,
  ): SqliteLauncherConfigStore = SqliteLauncherConfigStore(
    dao = dao ?: SQLiteLauncherConfigDao(LauncherDatabase(context, databaseName)),
    legacyReader = reader,
    dispatchers = RuntimeDispatchers.Default,
    timeSource = { 1234L },
  )

  private suspend fun seedLegacy(wallpaper: String, widgets: String) {
    dataStore.edit { preferences ->
      preferences[wallpaperKey] = wallpaper
      preferences[widgetsKey] = widgets
    }
  }

  private fun reopenStore(reader: LegacyConfigReader = legacyReader) {
    store.close()
    store = newStore(reader)
  }

  @Test
  fun real_datastore_imports_once_sanitizes_and_never_becomes_second_source_of_truth() = runBlocking {
    seedLegacy(
      WallpaperId.GRAPHITE.storageKey,
      listOf(
        WidgetId.PHOTO_GALLERY.storageKey,
        "unknown-widget",
        WidgetId.WEATHER.storageKey,
        WidgetId.PHOTO_GALLERY.storageKey,
        WidgetId.MINI_CLOCK.storageKey,
      ).joinToString(","),
    )

    val migrated = store.read()
    assertEquals(WallpaperId.GRAPHITE, migrated.wallpaperId)
    assertEquals(
      listOf(WidgetId.PHOTO_GALLERY, WidgetId.WEATHER, WidgetId.MINI_CLOCK),
      migrated.orderedWidgetIds,
    )
    assertEquals(0L, migrated.layoutRevision)
    assertEquals(1, reads)

    seedLegacy(WallpaperId.DUO.storageKey, WidgetId.GROK.storageKey)
    assertEquals(migrated, store.read())
    assertEquals(1, reads)

    reopenStore()
    assertEquals("Marker-1 DB must ignore changed legacy values after restart", migrated, store.read())
    assertEquals(1, reads)
    val untouchedLegacy = dataStore.data.first()
    assertEquals(WallpaperId.DUO.storageKey, untouchedLegacy[wallpaperKey])
    assertEquals(WidgetId.GROK.storageKey, untouchedLegacy[widgetsKey])
  }

  @Test
  fun corrupt_legacy_read_commits_safe_defaults_and_does_not_retry_forever() = runBlocking {
    var attempts = 0
    val failingReader = LegacyConfigReader {
      attempts++
      error("QA injected corrupt legacy file")
    }
    reopenStore(failingReader)

    assertEquals(LauncherConfiguration(WallpaperId.SPECTRUM, emptyList(), 0L), store.read())
    assertEquals(LauncherConfiguration(WallpaperId.SPECTRUM, emptyList(), 0L), store.read())
    assertEquals(1, attempts)

    reopenStore(legacyReader)
    seedLegacy(WallpaperId.DUO.storageKey, WidgetId.GROK.storageKey)
    assertEquals(LauncherConfiguration(WallpaperId.SPECTRUM, emptyList(), 0L), store.read())
    assertEquals(0, reads)
  }

  @Test
  fun failed_migration_is_retried_without_marker_or_partial_import() = runBlocking {
    seedLegacy(WallpaperId.QUINTET.storageKey, "${WidgetId.WEATHER.storageKey},${WidgetId.GROK.storageKey}")
    val delegate = SQLiteLauncherConfigDao(LauncherDatabase(context, databaseName))
    val failOnceDao = object : LauncherConfigDao by delegate {
      private var failures = 1
      override fun applyLegacyMigration(
        wallpaperKey: String,
        orderedWidgetIds: List<String>,
        updatedAtMs: Long,
      ): ConfigDbSnapshot {
        if (failures-- > 0) error("QA injected migration commit failure")
        return delegate.applyLegacyMigration(wallpaperKey, orderedWidgetIds, updatedAtMs)
      }
    }
    store.close()
    store = newStore(dao = failOnceDao)

    val failure = try {
      store.read()
      null
    } catch (expected: IllegalStateException) {
      expected
    }
    assertNotNull("First migration attempt must fail", failure)
    val snapshot = store.read()
    assertEquals(WallpaperId.QUINTET, snapshot.wallpaperId)
    assertEquals(listOf(WidgetId.WEATHER, WidgetId.GROK), snapshot.orderedWidgetIds)
    assertEquals(2, reads)
    assertEquals(1, delegate.readSnapshot().legacyMigrationVersion)
    delegate.close()
  }

  @Test
  fun observer_emits_only_complete_post_commit_wallpaper_and_layout_snapshots() = runBlocking {
    seedLegacy(WallpaperId.SPECTRUM.storageKey, "${WidgetId.WEATHER.storageKey},${WidgetId.PHOTO_GALLERY.storageKey}")
    val emissions = async(start = CoroutineStart.UNDISPATCHED) {
      withTimeout(5_000) { store.observe().take(3).toList() }
    }
    val initial = store.read()
    assertEquals(listOf(WidgetId.WEATHER, WidgetId.PHOTO_GALLERY), initial.orderedWidgetIds)

    store.setWallpaper(WallpaperId.GRAPHITE)
    val revision = store.replaceWidgetLayout(
      listOf(WidgetId.PHOTO_GALLERY, WidgetId.WEATHER),
      expectedRevision = 0L,
    )
    assertEquals(1L, revision)

    val values = emissions.await()
    assertEquals(3, values.size)
    assertEquals(initial, values[0])
    assertEquals(WallpaperId.GRAPHITE, values[1].wallpaperId)
    assertEquals(listOf(WidgetId.WEATHER, WidgetId.PHOTO_GALLERY), values[1].orderedWidgetIds)
    assertEquals(WallpaperId.GRAPHITE, values[2].wallpaperId)
    assertEquals(listOf(WidgetId.PHOTO_GALLERY, WidgetId.WEATHER), values[2].orderedWidgetIds)
    assertEquals(1L, values[2].layoutRevision)
  }

  @Test
  fun revision_conflict_is_typed_and_does_not_emit_or_modify_configuration() = runBlocking {
    seedLegacy(WallpaperId.SPECTRUM.storageKey, WidgetId.WEATHER.storageKey)
    val initial = store.read()
    val conflict = try {
      store.replaceWidgetLayout(listOf(WidgetId.GROK, WidgetId.WEATHER), expectedRevision = 4L)
      null
    } catch (expected: LayoutConflict) {
      expected
    }

    assertNotNull("Stale expected revision must conflict", conflict)
    assertEquals(0L, conflict?.actualRevision)
    assertEquals(initial, store.read())
    assertEquals(1L, store.replaceWidgetLayout(listOf(WidgetId.GROK, WidgetId.WEATHER), 0L))
  }

  @Test
  fun sqlite_and_legacy_access_never_runs_on_android_main_looper() = runBlocking {
    seedLegacy(WallpaperId.QUINTET.storageKey, WidgetId.WEATHER.storageKey)
    val mainAccess = AtomicBoolean(false)
    fun recordAccess() {
      if (Looper.myLooper() == Looper.getMainLooper()) mainAccess.set(true)
    }
    val delegate = SQLiteLauncherConfigDao(LauncherDatabase(context, databaseName))
    val recordingDao = object : LauncherConfigDao by delegate {
      override fun readSnapshot(): ConfigDbSnapshot {
        recordAccess()
        return delegate.readSnapshot()
      }
      override fun putPreference(key: String, value: String, updatedAtMs: Long) {
        recordAccess()
        delegate.putPreference(key, value, updatedAtMs)
      }
      override fun replaceWidgetLayout(orderedWidgetIds: List<String>, expectedRevision: Long?, updatedAtMs: Long): Long {
        recordAccess()
        return delegate.replaceWidgetLayout(orderedWidgetIds, expectedRevision, updatedAtMs)
      }
      override fun applyLegacyMigration(wallpaperKey: String, orderedWidgetIds: List<String>, updatedAtMs: Long): ConfigDbSnapshot {
        recordAccess()
        return delegate.applyLegacyMigration(wallpaperKey, orderedWidgetIds, updatedAtMs)
      }
      override fun resetUserConfiguration(updatedAtMs: Long): ConfigDbSnapshot {
        recordAccess()
        return delegate.resetUserConfiguration(updatedAtMs)
      }
    }
    val recordingReader = LegacyConfigReader {
      recordAccess()
      legacyReader.read()
    }
    store.close()
    store = newStore(recordingReader, recordingDao)

    val configuration = withTimeout(5_000) {
      CoroutineScope(Dispatchers.Main).async { store.read() }.await()
    }
    assertEquals(WallpaperId.QUINTET, configuration.wallpaperId)
    assertEquals(listOf(WidgetId.WEATHER), configuration.orderedWidgetIds)
    assertFalse("DAO or legacy access ran on the Android main looper", mainAccess.get())
    delegate.close()
  }

  @Test
  fun sqlite_layout_provider_exposes_readiness_revision_conflicts_and_validation() = runBlocking {
    seedLegacy(WallpaperId.SPECTRUM.storageKey, "${WidgetId.WEATHER.storageKey},${WidgetId.PHOTO_GALLERY.storageKey}")
    val provider = SqliteWidgetLayoutProvider(store, timeSource = { 999L })
    val capabilities = provider.capabilities().take(2).toList()
    assertEquals(listOf(false, true), capabilities.map { it.canReorder })

    val observed = provider.observeLayout().first { it is AsyncValue.Success } as AsyncValue.Success
    assertEquals(WidgetLayout(listOf(WidgetId.WEATHER, WidgetId.PHOTO_GALLERY), 0L), observed.value)
    assertEquals(999L, observed.updatedAtMs)

    val replacement = listOf(WidgetId.PHOTO_GALLERY, WidgetId.WEATHER)
    assertEquals(LayoutWriteResult.Success(1L), provider.replaceLayout(replacement, 0L))
    val conflict = provider.replaceLayout(listOf(WidgetId.GROK), 0L) as LayoutWriteResult.Failure
    assertEquals(ProviderErrorReason.CONFLICT, conflict.error.reason)
    val malformed = provider.replaceLayout(listOf(WidgetId.WEATHER, WidgetId.WEATHER), 1L) as LayoutWriteResult.Failure
    assertEquals(ProviderErrorReason.MALFORMED_DATA, malformed.error.reason)
    assertEquals(replacement, store.read().orderedWidgetIds)
    assertEquals(1L, store.read().layoutRevision)
  }

  @Test
  fun reset_restores_defaults_increments_revision_and_preserves_migration_marker() = runBlocking {
    seedLegacy(WallpaperId.DUO.storageKey, "${WidgetId.WEATHER.storageKey},${WidgetId.GROK.storageKey}")
    store.read()
    store.replaceWidgetLayout(listOf(WidgetId.GROK, WidgetId.WEATHER), 0L)

    val reset = store.resetUserConfiguration()
    assertEquals(LauncherConfiguration(WallpaperId.SPECTRUM, emptyList(), 2L), reset)
    seedLegacy(WallpaperId.QUINTET.storageKey, WidgetId.PHOTO_GALLERY.storageKey)
    reopenStore()
    assertEquals(reset, store.read())
    assertEquals(1, reads)
  }
}
