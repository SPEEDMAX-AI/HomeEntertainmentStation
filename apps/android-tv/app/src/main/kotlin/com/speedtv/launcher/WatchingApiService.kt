package com.speedtv.launcher

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.SharedPreferences
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.IBinder
import android.util.Log
import androidx.core.app.NotificationCompat
import androidx.core.app.ServiceCompat
import androidx.core.content.ContextCompat
import com.speedtv.launcher.runtime.data.RuntimeGraph
import com.speedtv.launcher.runtime.data.androidtv.IntentStepExecutor
import com.speedtv.launcher.runtime.data.watchingapi.WatchingApi
import com.speedtv.launcher.runtime.data.watchingapi.WatchingApiServer
import com.speedtv.launcher.runtime.data.watchingapi.WatchingApiSnapshot
import com.speedtv.launcher.runtime.data.watchingapi.WatchingAssetStore
import com.speedtv.launcher.runtime.domain.LauncherSnapshot
import com.speedtv.launcher.runtime.domain.model.MediaItem
import com.speedtv.launcher.runtime.domain.realSectionValue
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.flow.catch
import kotlinx.coroutines.launch

/**
 * Hosts the Relay TV HTTP server (`127.0.0.1:8787` by default) that the desktop shell reads through
 * `adb forward` and that a hub on the LAN drives through `POST /d1/execute`.
 *
 * The server used to live in [MainActivity], which failed in two ways: the API died with the
 * activity, and while another app (a streaming app, the stock home) held the foreground Android
 * froze the cached launcher process — the socket stayed in LISTEN, the kernel accepted
 * connections, but the handler threads never ran, so clients timed out. Running the server from a
 * foreground service keeps the process out of the cached bucket and decouples the API lifetime
 * from whatever is on screen.
 *
 * Bind host and device token come from the launcher settings (written by `am start` extras, see
 * `MainActivity.applyIntegrationExtras`), never from code. A non-loopback host without a token is
 * refused and the server stays on loopback.
 */
class WatchingApiService : Service() {
  private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
  private lateinit var assetStore: WatchingAssetStore
  private lateinit var settings: SharedPreferences
  private var server: WatchingApiServer? = null
  private var runningHost: String? = null
  private var runningToken: String? = null
  @Volatile private var snapshot = WatchingApiSnapshot()

  private val settingsListener = SharedPreferences.OnSharedPreferenceChangeListener { _, key ->
    if (key == WatchingApi.SETTING_TOKEN || key == WatchingApi.SETTING_HOST) startServer()
  }

  override fun onCreate() {
    super.onCreate()
    assetStore = WatchingAssetStore(applicationContext)
    settings = getSharedPreferences(SETTINGS_PREFS, MODE_PRIVATE)
    settings.registerOnSharedPreferenceChangeListener(settingsListener)
    startServer()
    scope.launch {
      RuntimeGraph.getInstance(applicationContext).repository.observeSnapshot()
        // Provider failures are already AsyncValue values; keep serving the last usable payload.
        .catch { error -> Log.w(TAG, "Watching API snapshot stream failed", error) }
        .collect(::applySnapshot)
    }
  }

  private fun startServer() {
    val token = settings.getString(WatchingApi.SETTING_TOKEN, null)?.trim().orEmpty()
    val configuredHost = settings.getString(WatchingApi.SETTING_HOST, null)?.trim().orEmpty()
      .ifEmpty { WatchingApi.HOST }
    val host = if (!WatchingApi.isLoopbackHost(configuredHost) && token.isEmpty()) {
      Log.w(TAG, "Watching API: ignoring host $configuredHost without a device token; staying on loopback")
      WatchingApi.HOST
    } else {
      configuredHost
    }
    // One `am start` writes the token and the host in two preference changes; rebind only when
    // the effective configuration actually differs from the running server.
    if (server?.isRunning == true && host == runningHost && token == runningToken) return
    server?.stop()
    server = null
    val api = WatchingApiServer(
      snapshotProvider = { snapshot },
      assetResolver = assetStore,
      launcherVersion = launcherVersionName(),
      host = host,
      token = token.takeIf { it.isNotEmpty() },
      stepExecutor = IntentStepExecutor(applicationContext),
      providerLabel = ::resolveProviderLabel,
      onError = { error -> Log.e(TAG, "Watching API error", error) },
    )
    server = api
    runningHost = host
    runningToken = token
    if (api.start()) {
      Log.i(
        TAG,
        "Watching API listening on http://$host:${api.boundPort ?: WatchingApi.PORT}/v1 " +
          "d1=${WatchingApi.D1_EXECUTE_PATH} token=${if (token.isEmpty()) "off" else "on"}",
      )
    } else {
      Log.w(TAG, "Watching API failed to bind $host:${WatchingApi.PORT}")
    }
  }

  override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
    if (!enterForeground()) {
      stopSelf()
      return START_NOT_STICKY
    }
    return START_STICKY
  }

  override fun onBind(intent: Intent?): IBinder? = null

  override fun onDestroy() {
    settings.unregisterOnSharedPreferenceChangeListener(settingsListener)
    scope.cancel()
    server?.stop()
    server = null
    super.onDestroy()
  }

  private fun applySnapshot(snapshot: LauncherSnapshot) {
    val continueWatching = snapshot.continueWatching.realSectionValue()
    val recommendations = snapshot.recommendations.realSectionValue()
    assetStore.update(continueWatching.orEmpty(), recommendations.orEmpty())
    this.snapshot = WatchingApiSnapshot(
      ready = continueWatching != null || recommendations != null,
      continueWatching = continueWatching.orEmpty(),
      recommendations = recommendations.orEmpty(),
    )
  }

  private fun enterForeground(): Boolean = try {
    ServiceCompat.startForeground(this, NOTIFICATION_ID, buildNotification(), foregroundServiceType())
    true
  } catch (error: Exception) {
    // Android 12+ refuses a foreground start from the background; the launcher is on screen when
    // it starts us, so this only happens on a system-initiated restart of the sticky service.
    Log.w(TAG, "Watching API service could not enter the foreground", error)
    false
  }

  private fun foregroundServiceType(): Int =
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
      ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE
    } else {
      0
    }

  private fun buildNotification(): Notification {
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
      val manager = getSystemService(NotificationManager::class.java)
      if (manager?.getNotificationChannel(CHANNEL_ID) == null) {
        manager?.createNotificationChannel(
          NotificationChannel(CHANNEL_ID, getString(R.string.watching_api_channel), NotificationManager.IMPORTANCE_MIN),
        )
      }
    }
    return NotificationCompat.Builder(this, CHANNEL_ID)
      .setSmallIcon(R.drawable.ic_tv)
      .setContentTitle(getString(R.string.watching_api_notification_title))
      .setContentText(getString(R.string.watching_api_notification_text))
      .setOngoing(true)
      .setPriority(NotificationCompat.PRIORITY_MIN)
      .build()
  }

  private fun launcherVersionName(): String = runCatching {
    packageManager.getPackageInfo(packageName, 0).versionName
  }.getOrNull()?.takeIf { it.isNotBlank() } ?: "1.0"

  private fun resolveProviderLabel(item: MediaItem): String {
    val fallback = WatchingApi.defaultProviderLabel(item)
    val pkg = item.sourcePackageName?.trim()?.takeIf { it.isNotEmpty() } ?: return fallback
    // Known packages / human-readable channel names resolve in the pure mapper already.
    if (fallback != pkg) return fallback
    val label = runCatching {
      packageManager.getApplicationLabel(packageManager.getApplicationInfo(pkg, 0)).toString().trim()
    }.getOrNull()
    return label?.takeIf { it.isNotEmpty() } ?: fallback
  }

  companion object {
    private const val TAG = "SpeedTV"
    private const val CHANNEL_ID = "watching_api"
    private const val NOTIFICATION_ID = 1701
    private const val SETTINGS_PREFS = "speedtv_settings"

    /** Starts (or keeps) the service in the foreground; call while the launcher is on screen. */
    fun start(context: Context) {
      runCatching {
        ContextCompat.startForegroundService(context, Intent(context, WatchingApiService::class.java))
      }.onFailure { error -> Log.w(TAG, "Could not start the Watching API service", error) }
    }
  }
}
