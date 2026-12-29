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
  fun milestone_2_does_not_require_broad_or_privileged_permissions() {
    @Suppress("DEPRECATION")
    val permissions = packageManager.getPackageInfo(packageName, PackageManager.GET_PERMISSIONS)
      .requestedPermissions.orEmpty()

    assertFalse(permissions.contains("android.permission.QUERY_ALL_PACKAGES"))
    assertFalse(permissions.contains("com.android.providers.tv.permission.ACCESS_ALL_EPG_DATA"))
    assertFalse(permissions.contains("com.android.providers.tv.permission.ACCESS_WATCHED_PROGRAMS"))
    assertFalse(permissions.contains("com.android.providers.tv.permission.WRITE_EPG_DATA"))
    assertFalse(permissions.contains("android.permission.MEDIA_CONTENT_CONTROL"))
    assertFalse(permissions.contains("android.permission.INTERNET"))
  }

  @Test
  fun backup_rules_include_only_main_configuration_db_and_exclude_legacy_journals_and_caches() {
    val legacyRules = readBackupRules(R.xml.backup_rules)
    assertEqualsRuleCounts(legacyRules, expectedIncludes = 1)
    assertRequiredBackupRules(legacyRules)

    val extractionRules = readBackupRules(R.xml.data_extraction_rules)
    assertEqualsRuleCounts(extractionRules, expectedIncludes = 2)
    assertRequiredBackupRules(extractionRules)
  }

  private fun assertEqualsRuleCounts(rules: List<BackupRule>, expectedIncludes: Int) {
    val includes = rules.filter { it.kind == "include" }
    assertTrue(includes.size == expectedIncludes)
    assertTrue(includes.all { it.domain == "database" && it.path == "speed_tv_launcher.db" })
  }

  private fun assertRequiredBackupRules(rules: List<BackupRule>) {
    val excluded = rules.filter { it.kind == "exclude" }.map { it.domain to it.path }.toSet()
    assertTrue("Legacy DataStore must be excluded", excluded.contains("file" to "datastore/launcher_preferences.preferences_pb"))
    assertTrue(excluded.contains("database" to "speed_tv_launcher.db-journal"))
    assertTrue(excluded.contains("database" to "speed_tv_launcher.db-wal"))
    assertTrue(excluded.contains("database" to "speed_tv_launcher.db-shm"))
    assertTrue(excluded.contains("database" to "runtime_cache.db"))
    assertTrue(excluded.contains("cache" to "."))
  }

  private data class BackupRule(val kind: String, val domain: String, val path: String)

  private fun readBackupRules(resourceId: Int): List<BackupRule> {
    val parser = context.resources.getXml(resourceId)
    val rules = mutableListOf<BackupRule>()
    var event = parser.eventType
    while (event != org.xmlpull.v1.XmlPullParser.END_DOCUMENT) {
      if (event == org.xmlpull.v1.XmlPullParser.START_TAG &&
        (parser.name == "include" || parser.name == "exclude")
      ) {
        rules += BackupRule(
          parser.name,
          parser.getAttributeValue(null, "domain").orEmpty(),
          parser.getAttributeValue(null, "path").orEmpty(),
        )
      }
      event = parser.next()
    }
    parser.close()
    return rules
  }

  @Test
  fun app_requests_no_network_permission_and_is_eligible_as_default_home() {
    @Suppress("DEPRECATION")
    val info = packageManager.getPackageInfo(packageName, PackageManager.GET_PERMISSIONS)
    assertFalse(info.requestedPermissions.orEmpty().contains("android.permission.INTERNET"))
    val home = Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_HOME).setPackage(packageName)
    @Suppress("DEPRECATION") val homeActivities = packageManager.queryIntentActivities(home, 0)
    assertTrue(
      "Speed TV must declare HOME + DEFAULT to be selectable as the device launcher",
      homeActivities.any { it.activityInfo.name == MainActivity::class.java.name },
    )
  }
}
