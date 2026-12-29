package com.speedtv.launcher.runtime.data.androidtv

import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.content.pm.ProviderInfo
import android.content.pm.ResolveInfo
import android.os.Build
import androidx.tvprovider.media.tv.TvContractCompat
import com.speedtv.launcher.runtime.domain.ProviderError
import com.speedtv.launcher.runtime.domain.ProviderErrorReason

// Must match the <uses-permission> name declared in AndroidManifest.xml.
// On Google TV this is a dangerous runtime permission granted by the user or
// via `adb shell pm grant <package> android.permission.READ_TV_LISTINGS`.
internal const val READ_TV_LISTINGS = "android.permission.READ_TV_LISTINGS"

internal fun leanbackQueryIntent(): Intent = Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_LEANBACK_LAUNCHER)

internal fun PackageManager.queryLeanbackActivities(): List<ResolveInfo> = if (Build.VERSION.SDK_INT >= 33) {
  queryIntentActivities(leanbackQueryIntent(), PackageManager.ResolveInfoFlags.of(0L))
} else {
  @Suppress("DEPRECATION") queryIntentActivities(leanbackQueryIntent(), 0)
}

internal fun PackageManager.resolveTvProvider(): ProviderInfo? = if (Build.VERSION.SDK_INT >= 33) {
  resolveContentProvider(TvContractCompat.AUTHORITY, PackageManager.ComponentInfoFlags.of(0L))
} else {
  @Suppress("DEPRECATION") resolveContentProvider(TvContractCompat.AUTHORITY, 0)
}

internal class TvProviderAccess(
  private val context: Context,
) {
  fun failure(): ProviderError? {
    if (Build.VERSION.SDK_INT < 26) {
      return ProviderError(ProviderErrorReason.UNAVAILABLE, "TvProvider requires Android 8 or newer")
    }
    if (context.checkPermission(READ_TV_LISTINGS, android.os.Process.myPid(), android.os.Process.myUid()) != PackageManager.PERMISSION_GRANTED) {
      return ProviderError(ProviderErrorReason.PERMISSION_DENIED, "READ_TV_LISTINGS is not granted")
    }
    return try {
      if (context.packageManager.resolveTvProvider() == null) {
        ProviderError(ProviderErrorReason.UNAVAILABLE, "TvProvider is not installed")
      } else {
        null
      }
    } catch (_: SecurityException) {
      ProviderError(ProviderErrorReason.PERMISSION_DENIED, "TvProvider capability check was denied")
    }
  }

  fun isPermissionDeclared(): Boolean = try {
    val packageInfo = if (Build.VERSION.SDK_INT >= 33) {
      context.packageManager.getPackageInfo(
        context.packageName,
        PackageManager.PackageInfoFlags.of(PackageManager.GET_PERMISSIONS.toLong()),
      )
    } else {
      @Suppress("DEPRECATION") context.packageManager.getPackageInfo(context.packageName, PackageManager.GET_PERMISSIONS)
    }
    packageInfo.requestedPermissions?.contains(READ_TV_LISTINGS) == true
  } catch (_: Exception) {
    false
  }

  fun isPermissionGranted(): Boolean = context.checkPermission(
    READ_TV_LISTINGS,
    android.os.Process.myPid(),
    android.os.Process.myUid(),
  ) == PackageManager.PERMISSION_GRANTED
}
