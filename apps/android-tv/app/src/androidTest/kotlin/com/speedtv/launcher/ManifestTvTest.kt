package com.speedtv.launcher

import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.content.pm.ActivityInfo
import android.content.pm.FeatureInfo
import androidx.test.core.app.ApplicationProvider
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ManifestTvTest {
  private val context = ApplicationProvider.getApplicationContext<Context>()
  private val packageManager = context.packageManager
  private val packageName = context.packageName

  @Test
  fun leanback_is_required_and_touchscreen_is_not_required() {
    @Suppress("DEPRECATION")
    val info = packageManager.getPackageInfo(packageName, PackageManager.GET_CONFIGURATIONS)
    val features = info.reqFeatures.orEmpty().associateBy { it.name }
    assertNotNull("Missing leanback feature declaration", features["android.software.leanback"])
    assertTrue(
      "Google TV v1 must require android.software.leanback",
      features.getValue("android.software.leanback").flags and FeatureInfo.FLAG_REQUIRED != 0,
    )
    assertNotNull("Missing touchscreen feature declaration", features["android.hardware.touchscreen"])
    assertTrue(
      "Touchscreen must remain optional for TV installs",
      features.getValue("android.hardware.touchscreen").flags and FeatureInfo.FLAG_REQUIRED == 0,
    )
  }

  @Test
  fun main_activity_is_exported_landscape_and_available_to_tv_and_debug_launchers() {
    val leanback = Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_LEANBACK_LAUNCHER).setPackage(packageName)
    val regular = Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_LAUNCHER).setPackage(packageName)
    @Suppress("DEPRECATION") val tvActivities = packageManager.queryIntentActivities(leanback, 0)
    @Suppress("DEPRECATION") val regularActivities = packageManager.queryIntentActivities(regular, 0)
    assertTrue(tvActivities.any { it.activityInfo.name == MainActivity::class.java.name })
    assertTrue(regularActivities.any { it.activityInfo.name == MainActivity::class.java.name })

    @Suppress("DEPRECATION")
    val info = packageManager.getPackageInfo(packageName, PackageManager.GET_ACTIVITIES)
    val activity = info.activities.orEmpty().single { it.name == MainActivity::class.java.name }
    assertTrue(activity.exported)
    assertEqualsActivityOrientation(ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE, activity.screenOrientation)
    assertNotNull(info.applicationInfo)
    assertTrue("A branded TV banner is required", info.applicationInfo!!.banner != 0)
  }

  private fun assertEqualsActivityOrientation(expected: Int, actual: Int) {
    assertTrue("Expected landscape orientation $expected but was $actual", expected == actual)
  }

  @Test
  fun app_requests_no_network_permission_and_does_not_replace_system_home() {
    @Suppress("DEPRECATION")
    val info = packageManager.getPackageInfo(packageName, PackageManager.GET_PERMISSIONS)
    assertFalse(info.requestedPermissions.orEmpty().contains("android.permission.INTERNET"))
    val home = Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_HOME).setPackage(packageName)
    @Suppress("DEPRECATION") val homeActivities = packageManager.queryIntentActivities(home, 0)
    assertFalse(homeActivities.any { it.activityInfo.packageName == packageName })
  }
}
