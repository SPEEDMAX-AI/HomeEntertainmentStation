package com.speedtv.launcher.ui.settings

import android.Manifest
import android.accessibilityservice.AccessibilityServiceInfo
import android.app.AppOpsManager
import android.app.admin.DevicePolicyManager
import android.content.ComponentName
import android.content.Context
import android.content.pm.PackageManager
import android.os.Process
import android.provider.Settings
import android.view.accessibility.AccessibilityManager
import com.speedtv.launcher.HomeRedirectService
import com.speedtv.launcher.LauncherNotificationListener
import com.speedtv.launcher.runtime.data.androidtv.READ_TV_LISTINGS

data class SettingsHealth(
  val homeRedirectActive: Boolean,
  val tvListingsGranted: Boolean,
  val usageAccessGranted: Boolean,
  val notificationListenerEnabled: Boolean,
  val deviceOwner: Boolean,
)

/** Read-only health/permission snapshot for the in-launcher Settings hub. */
object SettingsHealthInspector {
  private const val ENABLED_NOTIFICATION_LISTENERS = "enabled_notification_listeners"

  fun inspect(context: Context): SettingsHealth = SettingsHealth(
    homeRedirectActive = safeCheck { homeRedirectActive(context) },
    tvListingsGranted = safeCheck {
      context.checkSelfPermission(READ_TV_LISTINGS) == PackageManager.PERMISSION_GRANTED
    },
    usageAccessGranted = safeCheck { usageAccessGranted(context) },
    notificationListenerEnabled = safeCheck { notificationListenerEnabled(context) },
    deviceOwner = safeCheck {
      context.getSystemService(DevicePolicyManager::class.java)?.isDeviceOwnerApp(context.packageName) == true
    },
  )

  private fun homeRedirectActive(context: Context): Boolean {
    val expected = ComponentName(context.packageName, HomeRedirectService::class.java.name)
    val secureSetting = Settings.Secure.getString(
      context.contentResolver,
      Settings.Secure.ENABLED_ACCESSIBILITY_SERVICES,
    )
    if (componentListed(secureSetting, expected)) return true
    val manager = context.getSystemService(AccessibilityManager::class.java) ?: return false
    return manager.getEnabledAccessibilityServiceList(AccessibilityServiceInfo.FEEDBACK_ALL_MASK).any { info ->
      val serviceInfo = info.resolveInfo?.serviceInfo ?: return@any false
      serviceInfo.packageName == expected.packageName && serviceInfo.name == expected.className
    }
  }

  private fun usageAccessGranted(context: Context): Boolean {
    val appOps = context.getSystemService(AppOpsManager::class.java) ?: return false
    @Suppress("DEPRECATION")
    val mode = appOps.checkOpNoThrow(
      AppOpsManager.OPSTR_GET_USAGE_STATS,
      Process.myUid(),
      context.packageName,
    )
    return mode == AppOpsManager.MODE_ALLOWED
  }

  private fun notificationListenerEnabled(context: Context): Boolean {
    val expected = ComponentName(context.packageName, LauncherNotificationListener::class.java.name)
    val secureSetting = Settings.Secure.getString(
      context.contentResolver,
      ENABLED_NOTIFICATION_LISTENERS,
    )
    return componentListed(secureSetting, expected)
  }

  private fun componentListed(raw: String?, expected: ComponentName): Boolean {
    if (raw.isNullOrBlank()) return false
    return raw.split(':').any { entry ->
      val trimmed = entry.trim()
      if (trimmed.isEmpty()) return@any false
      val parsed = ComponentName.unflattenFromString(trimmed)
      if (parsed != null) {
        parsed.packageName == expected.packageName && parsed.className == expected.className
      } else {
        trimmed == expected.flattenToString() || trimmed == expected.flattenToShortString()
      }
    }
  }

  private inline fun safeCheck(block: () -> Boolean): Boolean = try {
    block()
  } catch (_: Exception) {
    false
  }
}
