package com.speedtv.launcher.runtime.data.config

import android.content.Context
import com.speedtv.launcher.runtime.data.RuntimeDispatchers
import com.speedtv.launcher.runtime.data.config.ConfigSanitizer.toDomain
import com.speedtv.launcher.runtime.domain.config.LauncherConfiguration
import com.speedtv.launcher.runtime.domain.config.LauncherConfigStore
import com.speedtv.launcher.runtime.domain.model.WallpaperId
import com.speedtv.launcher.runtime.domain.model.WidgetId
import java.io.Closeable
import kotlinx.coroutines.channels.BufferOverflow
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.onStart
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext

class SqliteLauncherConfigStore(
  private val dao: LauncherConfigDao,
  legacyReader: LegacyConfigReader,
  private val dispatchers: RuntimeDispatchers = RuntimeDispatchers.Default,
  private val timeSource: () -> Long = System::currentTimeMillis,
) : LauncherConfigStore, Closeable {
  constructor(
    context: Context,
    dispatchers: RuntimeDispatchers = RuntimeDispatchers.Default,
    legacyReader: LegacyConfigReader = DataStoreLegacyConfigReader(context),
    timeSource: () -> Long = System::currentTimeMillis,
  ) : this(
    dao = SQLiteLauncherConfigDao(LauncherDatabase(context)),
    legacyReader = legacyReader,
    dispatchers = dispatchers,
    timeSource = timeSource,
  )

  private val migrator = LauncherConfigMigrator(dao, legacyReader, timeSource)
  private val writes = Mutex()
  private val changes = MutableSharedFlow<LauncherConfiguration>(
    replay = 1,
    extraBufferCapacity = 1,
    onBufferOverflow = BufferOverflow.DROP_OLDEST,
  )
  private var migrated = false

  override suspend fun read(): LauncherConfiguration = withContext(dispatchers.io) {
    writes.withLock { readMigratedLocked() }
  }

  override fun observe(): Flow<LauncherConfiguration> = changes
    .onStart { emit(read()) }
    .distinctUntilChanged()

  override suspend fun setWallpaper(id: WallpaperId) {
    withContext(dispatchers.io) {
      writes.withLock {
        ensureMigratedLocked()
        dao.putPreference(ConfigKeys.SELECTED_WALLPAPER, id.storageKey, timeSource())
        changes.tryEmit(readSnapshotLocked())
      }
    }
  }

  override suspend fun replaceWidgetLayout(
    orderedIds: List<WidgetId>,
    expectedRevision: Long?,
  ): Long = withContext(dispatchers.io) {
    writes.withLock {
      ensureMigratedLocked()
      val keys = ConfigSanitizer.requireValidLayout(orderedIds)
      val revision = dao.replaceWidgetLayout(keys, expectedRevision, timeSource())
      changes.tryEmit(readSnapshotLocked())
      revision
    }
  }

  override suspend fun resetUserConfiguration(): LauncherConfiguration = withContext(dispatchers.io) {
    writes.withLock {
      ensureMigratedLocked()
      val snapshot = ConfigSanitizer.run { dao.resetUserConfiguration(timeSource()).toDomain() }
      migrated = true
      changes.tryEmit(snapshot)
      snapshot
    }
  }

  override fun close() {
    (dao as? SQLiteLauncherConfigDao)?.close()
  }

  private suspend fun readMigratedLocked(): LauncherConfiguration {
    ensureMigratedLocked()
    return readSnapshotLocked()
  }

  private suspend fun ensureMigratedLocked() {
    if (migrated) return
    migrator.migrateIfNeeded()
    migrated = true
  }

  private fun readSnapshotLocked(): LauncherConfiguration = ConfigSanitizer.run { dao.readSnapshot().toDomain() }
}
