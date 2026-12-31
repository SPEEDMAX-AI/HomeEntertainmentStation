package com.speedtv.launcher

import android.app.ActivityManager
import android.app.admin.DevicePolicyManager
import android.app.role.RoleManager
import android.content.pm.PackageManager
import android.content.ComponentName
import android.content.Intent
import android.content.IntentFilter
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import androidx.activity.ComponentActivity
import androidx.activity.OnBackPressedCallback
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.viewModels
import androidx.lifecycle.lifecycleScope
import kotlinx.coroutines.launch
import com.speedtv.launcher.runtime.data.RuntimeGraph
import com.speedtv.launcher.runtime.data.watchingapi.WatchingApi
import com.speedtv.launcher.runtime.data.watchingapi.WatchingApiServer
import com.speedtv.launcher.runtime.data.watchingapi.WatchingApiSnapshot
import com.speedtv.launcher.runtime.data.watchingapi.WatchingAssetStore
import com.speedtv.launcher.runtime.domain.model.MediaItem
import com.speedtv.launcher.ui.LauncherAction
import com.speedtv.launcher.ui.LauncherScreen
import com.speedtv.launcher.ui.LauncherViewModel
import com.speedtv.launcher.ui.LauncherViewModelFactory
import com.speedtv.launcher.ui.SystemSettingsTarget
import com.speedtv.launcher.ui.theme.SpeedTvTheme

class MainActivity : ComponentActivity() {
  private val runtimeGraph: RuntimeGraph by lazy(LazyThreadSafetyMode.NONE) {
    RuntimeGraph.getInstance(applicationContext)
  }
  private val viewModel: LauncherViewModel by viewModels {
    LauncherViewModelFactory(runtimeGraph)
  }
  private lateinit var watchingApiServer: WatchingApiServer
  private lateinit var watchingAssetStore: WatchingAssetStore
  @Volatile private var watchingApiSnapshot = WatchingApiSnapshot()

  override fun onResume() {
    super.onResume()
    applyDeviceOwnerHomePolicy()
  }

  /**
   * Official dedicated-device path: when provisioned as Device Owner, register
   * this activity as the persistent preferred HOME. The stock launcher stays
   * installed and no system package is disabled.
   */
  private fun applyDeviceOwnerHomePolicy() {
    val policy = getSystemService(DevicePolicyManager::class.java) ?: return
    if (!policy.isDeviceOwnerApp(packageName)) return
    val admin = ComponentName(this, SpeedTvDeviceAdminReceiver::class.java)
    val homeFilter = IntentFilter(Intent.ACTION_MAIN).apply {
      addCategory(Intent.CATEGORY_HOME)
      addCategory(Intent.CATEGORY_DEFAULT)
    }
    runCatching {
      policy.addPersistentPreferredActivity(admin, homeFilter, ComponentName(this, MainActivity::class.java))
    }.onSuccess {
      android.util.Log.i("SpeedTV", "Persistent HOME policy applied")
    }.onFailure { error ->
      android.util.Log.e("SpeedTV", "Persistent HOME policy failed", error)
    }

    // NOTE: TCL's firmware resolves HOME strictly by priority and ignores the
    // preferred activity. Hiding stock HOME packages is intentionally NOT
    // used here; the stock launcher and setup package stay visible/untouched.
  }

  /** Option 1: standard user-consented default Home request; no system overrides. */
  private fun requestHomeRoleOnce() {
    if (Build.VERSION.SDK_INT < 29) return
    val roles = getSystemService(RoleManager::class.java) ?: return
    if (!roles.isRoleAvailable(RoleManager.ROLE_HOME) || roles.isRoleHeld(RoleManager.ROLE_HOME)) return
    val prefs = getSharedPreferences("home_role_request", MODE_PRIVATE)
    if (prefs.getBoolean("asked", false)) return
    prefs.edit().putBoolean("asked", true).apply()
    runCatching {
      startActivityForResult(roles.createRequestRoleIntent(RoleManager.ROLE_HOME), REQUEST_HOME_ROLE)
    }
  }

  /**
   * Emergency/reversible restore: receiving this intent extra unhides the
   * stock launcher, clears the Lock Task allowlist and exits Lock Task.
   */
  private fun restoreStockLauncherIfRequested(intent: Intent?): Boolean {
    if (intent?.getBooleanExtra(EXTRA_RESTORE_STOCK_LAUNCHER, false) != true) return false
    val policy = getSystemService(DevicePolicyManager::class.java)
    if (policy?.isDeviceOwnerApp(packageName) == true) {
      val admin = ComponentName(this, SpeedTvDeviceAdminReceiver::class.java)
      listOf(STOCK_LAUNCHER_PACKAGE, SETUP_WRAITH_PACKAGE).forEach { pkg ->
        runCatching { policy.setApplicationHidden(admin, pkg, false) }
          .onSuccess { android.util.Log.i("SpeedTV", "Restored $pkg") }
          .onFailure { android.util.Log.e("SpeedTV", "Restore $pkg failed", it) }
      }
      runCatching { policy.setLockTaskPackages(admin, emptyArray()) }
      runCatching { policy.setLockTaskFeatures(admin, DevicePolicyManager.LOCK_TASK_FEATURE_NONE) }
    }
    val activityManager = getSystemService(ActivityManager::class.java)
    if (activityManager?.lockTaskModeState != ActivityManager.LOCK_TASK_MODE_NONE) {
      runCatching { stopLockTask() }
    }
    finish()
    return true
  }

  /**
   * Applies integration settings passed as intent extras, e.g.
   * adb shell am start -n com.speedtv.launcher/.MainActivity \
   *   --es steam_mac "AA:BB:CC:DD:EE:FF" --es steam_ip "192.168.1.99" \
   *   --es steam_hdmi_input "HDMI 4"
   */
  private fun applyIntegrationExtras(intent: Intent?) {
    if (intent == null) return
    val keys = listOf(
      "tmdb_api_key", "iptv_playlist_url", "iptv_xtream_server", "iptv_xtream_user",
      "iptv_xtream_pass", "iptv_epg_url", "steam_mac", "steam_ip", "steam_hdmi_input",
      "weather_city", "weather_lat", "weather_lon", "weather_place",
    )
    val prefs = getSharedPreferences("speedtv_settings", MODE_PRIVATE)
    var changed = false
    for (key in keys) {
      val value = intent.getStringExtra(key) ?: continue
      prefs.edit().putString(key, value.trim()).apply()
      changed = true
    }
    if (changed) android.util.Log.i("SpeedTV", "Integration settings updated from intent")
  }

  override fun onNewIntent(intent: Intent) {
    super.onNewIntent(intent)
    setIntent(intent)
    if (restoreStockLauncherIfRequested(intent)) return
    applyIntegrationExtras(intent)
    applyDeviceOwnerHomePolicy()
  }

  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)
    android.util.Log.i("SpeedTV", "MainActivity onCreate savedInstanceState=${savedInstanceState != null}")
    if (restoreStockLauncherIfRequested(intent)) return
    applyIntegrationExtras(intent)
    applyDeviceOwnerHomePolicy()
    requestHomeRoleOnce()
    onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
      override fun handleOnBackPressed() {
        // This mock never finishes on Back; the ViewModel owns overlay dismissal.
        viewModel.onAction(LauncherAction.CloseOverlay)
      }
    })
    startWatchingApiServer()
    enableEdgeToEdge()
    setContent {
      SpeedTvTheme {
        LauncherScreen(
          viewModel = viewModel,
          onOpenSearch = {
            // Google TV's Assistant trampoline handles ACTION_ASSIST (Google search/voice).
            runCatching {
              startActivity(Intent(Intent.ACTION_ASSIST).addCategory(Intent.CATEGORY_DEFAULT))
            }.isSuccess
          },
          onOpenSettings = { launchSystemSettings(SystemSettingsTarget.SYSTEM) },
          onOpenSystemSettings = { target -> launchSystemSettings(target) },
        )
      }
    }
  }

  /**
   * Starts the loopback-only Relay TV Watching API (127.0.0.1:8787) for the lifetime of the
   * launcher Activity. The desktop UI reaches it through `adb forward tcp:8787 tcp:8787`.
   */
  private fun startWatchingApiServer() {
    watchingAssetStore = WatchingAssetStore(applicationContext)
    val server = WatchingApiServer(
      snapshotProvider = { watchingApiSnapshot },
      assetResolver = watchingAssetStore,
      launcherVersion = launcherVersionName(),
      providerLabel = ::resolveWatchingProviderLabel,
      onError = { error -> android.util.Log.e("SpeedTV", "Watching API error", error) },
    )
    watchingApiServer = server
    if (server.start()) {
      android.util.Log.i("SpeedTV", "Watching API listening on ${WatchingApi.baseUrl(server.boundPort ?: WatchingApi.PORT)}/v1")
    } else {
      android.util.Log.w("SpeedTV", "Watching API failed to bind ${WatchingApi.HOST}:${WatchingApi.PORT}")
    }
    lifecycleScope.launch {
      viewModel.uiState.collect { state ->
        val continueWatching = state.watchingContinueWatching.orEmpty()
        val recommendations = state.watchingRecommendations.orEmpty()
        watchingAssetStore.update(continueWatching, recommendations)
        watchingApiSnapshot = WatchingApiSnapshot(
          ready = state.watchingDataReady,
          continueWatching = continueWatching,
          recommendations = recommendations,
        )
      }
    }
  }

  private fun launcherVersionName(): String = runCatching {
    packageManager.getPackageInfo(packageName, 0).versionName
  }.getOrNull()?.takeIf { it.isNotBlank() } ?: "1.0"

  private fun resolveWatchingProviderLabel(item: MediaItem): String {
    val fallback = WatchingApi.defaultProviderLabel(item)
    val pkg = item.sourcePackageName?.trim()?.takeIf { it.isNotEmpty() } ?: return fallback
    // Known packages / human-readable channel names resolve in the pure mapper already.
    if (fallback != pkg) return fallback
    val label = runCatching {
      packageManager.getApplicationLabel(packageManager.getApplicationInfo(pkg, 0)).toString().trim()
    }.getOrNull()
    return label?.takeIf { it.isNotEmpty() } ?: fallback
  }

  override fun onDestroy() {
    if (::watchingApiServer.isInitialized) watchingApiServer.stop()
    super.onDestroy()
  }

  /**
   * Opens the requested Android TV settings screen. If a device does not expose
   * a dedicated screen (for example Usage Access on some TV builds), fall back
   * to the top-level system Settings screen.
   */
  private fun launchSystemSettings(target: SystemSettingsTarget): Boolean {
    val action = when (target) {
      SystemSettingsTarget.SYSTEM -> Settings.ACTION_SETTINGS
      SystemSettingsTarget.NETWORK -> Settings.ACTION_WIFI_SETTINGS
      SystemSettingsTarget.ACCESSIBILITY -> Settings.ACTION_ACCESSIBILITY_SETTINGS
      SystemSettingsTarget.USAGE_ACCESS -> Settings.ACTION_USAGE_ACCESS_SETTINGS
    }
    fun launch(settingsAction: String): Boolean = runCatching {
      startActivity(Intent(settingsAction))
    }.isSuccess
    return launch(action) || (action != Settings.ACTION_SETTINGS && launch(Settings.ACTION_SETTINGS))
  }

  private companion object {
    const val REQUEST_HOME_ROLE = 7001
    const val STOCK_LAUNCHER_PACKAGE = "com.google.android.apps.tv.launcherx"
    const val SETUP_WRAITH_PACKAGE = "com.google.android.tungsten.setupwraith"
    const val EXTRA_RESTORE_STOCK_LAUNCHER = "restore_stock_launcher"
  }
}
