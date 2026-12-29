package com.speedtv.launcher.runtime.data

import android.content.Context
import com.speedtv.launcher.clock.LauncherClock
import com.speedtv.launcher.clock.SystemLauncherClock
import com.speedtv.launcher.data.LauncherPreferencesStore
import com.speedtv.launcher.runtime.data.androidtv.AndroidTvCapabilityProbe
import com.speedtv.launcher.runtime.data.androidtv.MediaSessionManagerProvider
import com.speedtv.launcher.runtime.data.androidtv.PackageManagerAppCatalog
import com.speedtv.launcher.runtime.data.androidtv.PackageManagerAppLauncher
import com.speedtv.launcher.runtime.data.androidtv.TvInputManagerInputProvider
import com.speedtv.launcher.runtime.data.androidtv.TvProviderContentProvider
import com.speedtv.launcher.runtime.data.androidtv.TvProviderMediaLauncher
import com.speedtv.launcher.runtime.data.androidtv.TvProviderRecommendationProvider
import com.speedtv.launcher.runtime.data.config.SqliteLauncherConfigStore
import com.speedtv.launcher.runtime.data.config.SqliteLauncherPreferencesStore
import com.speedtv.launcher.runtime.data.config.SqliteWidgetLayoutProvider
import com.speedtv.launcher.runtime.data.local.LocalMockAppCatalog
import com.speedtv.launcher.runtime.data.local.LocalMockAppLauncher
import com.speedtv.launcher.runtime.data.local.LocalMockContentProvider
import com.speedtv.launcher.runtime.data.local.LocalMockInputProvider
import com.speedtv.launcher.runtime.data.local.LocalMockMediaLauncher
import com.speedtv.launcher.runtime.data.local.LocalMockWidgetDataProvider
import com.speedtv.launcher.runtime.domain.ActionResult
import com.speedtv.launcher.runtime.domain.CapabilityDiscovery
import com.speedtv.launcher.runtime.domain.LauncherRepository
import com.speedtv.launcher.runtime.domain.RuntimeFeatureFlags
import com.speedtv.launcher.runtime.domain.RuntimeProvider
import com.speedtv.launcher.runtime.domain.SourceMode
import com.speedtv.launcher.runtime.domain.WidgetLayoutProvider
import com.speedtv.launcher.runtime.domain.config.LauncherConfigStore
import com.speedtv.launcher.runtime.domain.model.MediaItem
import com.speedtv.launcher.runtime.domain.providers.AppLauncher
import com.speedtv.launcher.runtime.domain.providers.MediaLauncher
import java.io.Closeable

/** One manual-DI graph per process. No database/provider object is created by a composable. */
class RuntimeGraph(
  applicationContext: Context,
  val flags: RuntimeFeatureFlags = RuntimeFeatureFlags(),
  val dispatchers: RuntimeDispatchers = RuntimeDispatchers.Default,
  timeSource: () -> Long = System::currentTimeMillis,
) : Closeable {
  private val appContext = applicationContext.applicationContext
  private val sqliteStore = SqliteLauncherConfigStore(appContext, dispatchers, timeSource = timeSource)

  val configStore: LauncherConfigStore = sqliteStore
  val preferencesStore: LauncherPreferencesStore = SqliteLauncherPreferencesStore(configStore)
  val widgetLayoutProvider: WidgetLayoutProvider = SqliteWidgetLayoutProvider(configStore, timeSource)
  val clock: LauncherClock = SystemLauncherClock(timeSource = timeSource)
  val cache = RuntimeCache()
  val capabilityDiscovery: CapabilityDiscovery = AndroidTvCapabilityProbe(appContext, dispatchers)

  private val mockAppLauncher = LocalMockAppLauncher()
  private val mockMediaLauncher = LocalMockMediaLauncher()

  val registry: DefaultProviderRegistry
  val repository: LauncherRepository

  init {
    val platformEnabled = flags.sourceMode != SourceMode.MOCK_ONLY
    val packageAppsEnabled = platformEnabled && flags.enablePackageManagerApps
    val tvContentEnabled = platformEnabled && flags.enableTvProviderContent
    val tvRecommendationsEnabled = platformEnabled && flags.enableTvProviderRecommendations
    val tvInputsEnabled = platformEnabled && flags.enableTvInputs
    val mediaSessionsEnabled = platformEnabled && flags.enableMediaSessions
    val timeout = flags.providerQueryTimeoutMs

    val providers = mutableListOf<RuntimeProvider>(
      LocalMockContentProvider(timeSource = timeSource),
      LocalMockInputProvider(timeSource = timeSource),
      LocalMockAppCatalog(timeSource = timeSource),
      LocalMockWidgetDataProvider(timeSource = timeSource),
    )
    if (packageAppsEnabled) {
      providers += PackageManagerAppCatalog(appContext, dispatchers, timeout, timeSource = timeSource)
    }
    if (tvContentEnabled) {
      providers += TvProviderContentProvider(appContext, dispatchers, timeout, timeSource = timeSource)
    }
    if (tvRecommendationsEnabled) {
      providers += TvProviderRecommendationProvider(appContext, dispatchers, timeout, timeSource = timeSource)
    }
    if (tvInputsEnabled) {
      providers += TvInputManagerInputProvider(appContext, dispatchers, timeout, timeSource = timeSource)
    }
    if (mediaSessionsEnabled) {
      providers += MediaSessionManagerProvider(appContext, dispatchers, timeSource = timeSource)
    }
    registry = DefaultProviderRegistry(providers)

    val systemAppLauncher = if (packageAppsEnabled) PackageManagerAppLauncher(appContext, dispatchers) else null
    val appLauncher = object : AppLauncher {
      override suspend fun launch(appId: String): ActionResult =
        if (systemAppLauncher != null && '/' in appId) systemAppLauncher.launch(appId) else mockAppLauncher.launch(appId)
    }
    val systemMediaLauncher = if (tvContentEnabled || tvRecommendationsEnabled) {
      TvProviderMediaLauncher(appContext, dispatchers)
    } else {
      null
    }
    val mediaLauncher = object : MediaLauncher {
      override suspend fun open(media: MediaItem): ActionResult =
        if (systemMediaLauncher != null && media.sourceProviderId?.startsWith("tvprovider") == true) {
          systemMediaLauncher.open(media)
        } else {
          mockMediaLauncher.open(media)
        }
    }
    repository = AggregatingLauncherRepository(
      registry = registry,
      layoutProvider = widgetLayoutProvider,
      flags = flags,
      appLauncher = appLauncher,
      mediaLauncher = mediaLauncher,
      cache = cache,
      timeSource = timeSource,
    )
  }

  /** Tests may close their own graph. MainActivity deliberately does not close the process graph. */
  override fun close() {
    cache.clear()
    sqliteStore.close()
  }

  companion object {
    @Volatile private var processInstance: RuntimeGraph? = null

    fun getInstance(context: Context): RuntimeGraph = processInstance ?: synchronized(this) {
      processInstance ?: RuntimeGraph(
        applicationContext = context.applicationContext,
        flags = RuntimeFeatureFlags.DeviceIntegration,
      ).also { processInstance = it }
    }

    internal fun resetProcessInstanceForTest() {
      synchronized(this) {
        processInstance?.close()
        processInstance = null
      }
    }
  }
}
