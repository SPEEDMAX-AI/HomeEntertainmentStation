package com.speedtv.launcher.runtime.data.androidtv

import android.app.role.RoleManager
import android.content.Context
import android.content.pm.PackageManager
import android.media.tv.TvInputManager
import android.net.Uri
import android.os.Build
import android.provider.BaseColumns
import androidx.tvprovider.media.tv.TvContractCompat
import com.speedtv.launcher.runtime.data.RuntimeDispatchers
import com.speedtv.launcher.runtime.domain.CapabilityDiscovery
import com.speedtv.launcher.runtime.domain.CapabilityReport
import com.speedtv.launcher.runtime.domain.CapabilityStatus
import kotlinx.coroutines.withContext

class AndroidTvCapabilityProbe(
  context: Context,
  private val dispatchers: RuntimeDispatchers = RuntimeDispatchers.Default,
) : CapabilityDiscovery {
  private val appContext = context.applicationContext

  override suspend fun discover(): CapabilityReport = withContext(dispatchers.io) {
    val access = TvProviderAccess(appContext)
    val accessFailure = access.failure()
    val watchNext = if (accessFailure == null) {
      queryCount(TvContractCompat.WatchNextPrograms.CONTENT_URI)
    } else {
      QueryCount(accessFailure.reason.toCapabilityStatus(), null)
    }
    val preview = if (accessFailure == null) {
      queryCount(TvContractCompat.PreviewPrograms.CONTENT_URI)
    } else {
      QueryCount(accessFailure.reason.toCapabilityStatus(), null)
    }
    val apps = try {
      appContext.packageManager.queryLeanbackActivities().count { it.activityInfo?.packageName != appContext.packageName }
    } catch (_: Exception) {
      0
    }
    val inputs = try {
      appContext.getSystemService(TvInputManager::class.java)?.tvInputList.orEmpty()
    } catch (_: Exception) {
      emptyList()
    }
    val homeRole = if (Build.VERSION.SDK_INT >= 29) {
      try {
        appContext.getSystemService(RoleManager::class.java)?.isRoleAvailable(RoleManager.ROLE_HOME)
      } catch (_: Exception) {
        null
      }
    } else {
      null
    }
    CapabilityReport(
      leanbackSupported = appContext.packageManager.hasSystemFeature(PackageManager.FEATURE_LEANBACK),
      readTvListingsDeclared = access.isPermissionDeclared(),
      readTvListingsGranted = access.isPermissionGranted(),
      tvProviderAvailable = try { appContext.packageManager.resolveTvProvider() != null } catch (_: Exception) { false },
      watchNextStatus = watchNext.status,
      watchNextVisibleRowCount = watchNext.count,
      previewStatus = preview.status,
      previewVisibleRowCount = preview.count,
      leanbackActivityCount = apps,
      tvInputCount = inputs.size,
      tvInputTypes = inputs.map { it.type }.distinct().sorted(),
      homeRoleAvailable = homeRole,
      notificationListenerGranted = null,
    )
  }

  private fun queryCount(uri: Uri): QueryCount = try {
    appContext.contentResolver.query(uri, arrayOf(BaseColumns._ID), null, null, null)?.use { cursor ->
      QueryCount(if (cursor.count == 0) CapabilityStatus.EMPTY else CapabilityStatus.AVAILABLE, cursor.count)
    } ?: QueryCount(CapabilityStatus.UNAVAILABLE, null)
  } catch (_: SecurityException) {
    QueryCount(CapabilityStatus.PERMISSION_DENIED, null)
  } catch (_: IllegalArgumentException) {
    QueryCount(CapabilityStatus.UNAVAILABLE, null)
  } catch (_: Exception) {
    QueryCount(CapabilityStatus.UNKNOWN, null)
  }

  private data class QueryCount(val status: CapabilityStatus, val count: Int?)
}

private fun com.speedtv.launcher.runtime.domain.ProviderErrorReason.toCapabilityStatus(): CapabilityStatus = when (this) {
  com.speedtv.launcher.runtime.domain.ProviderErrorReason.EMPTY -> CapabilityStatus.EMPTY
  com.speedtv.launcher.runtime.domain.ProviderErrorReason.PERMISSION_DENIED -> CapabilityStatus.PERMISSION_DENIED
  com.speedtv.launcher.runtime.domain.ProviderErrorReason.TIMEOUT -> CapabilityStatus.TIMEOUT
  com.speedtv.launcher.runtime.domain.ProviderErrorReason.MALFORMED_DATA -> CapabilityStatus.MALFORMED_DATA
  com.speedtv.launcher.runtime.domain.ProviderErrorReason.UNAVAILABLE,
  com.speedtv.launcher.runtime.domain.ProviderErrorReason.OFFLINE,
  com.speedtv.launcher.runtime.domain.ProviderErrorReason.CONFLICT,
  -> CapabilityStatus.UNAVAILABLE
  com.speedtv.launcher.runtime.domain.ProviderErrorReason.UNKNOWN -> CapabilityStatus.UNKNOWN
}
