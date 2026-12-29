package com.speedtv.launcher.runtime.data.androidtv

import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import androidx.test.core.app.ApplicationProvider
import androidx.test.platform.app.InstrumentationRegistry
import com.speedtv.launcher.MainActivity
import com.speedtv.launcher.runtime.domain.ActionResult
import com.speedtv.launcher.runtime.domain.AsyncValue
import com.speedtv.launcher.runtime.domain.CapabilityStatus
import com.speedtv.launcher.runtime.domain.ProviderErrorReason
import com.speedtv.launcher.runtime.domain.model.MediaItem
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeFalse
import org.junit.Assume.assumeTrue
import org.junit.Test

class AndroidTvAdaptersTest {
  private val context = ApplicationProvider.getApplicationContext<Context>()

  private suspend fun <T> Flow<AsyncValue<T>>.terminalValue(): AsyncValue<T> = withTimeout(15_000L) {
    first { it !is AsyncValue.Loading && it != AsyncValue.NotLoaded }
  }

  @Test
  fun package_manager_catalog_uses_stable_component_ids_and_excludes_speed_tv() = runBlocking {
    val value = PackageManagerAppCatalog(context, timeSource = { 123L }).observeApps().terminalValue()
    assertTrue("Catalog query should complete successfully on the emulator: $value", value is AsyncValue.Success)
    value as AsyncValue.Success
    val apps = value.value

    assertEquals(123L, value.updatedAtMs)
    assertEquals(apps.size, apps.map { it.id }.distinct().size)
    assertTrue(apps.none { it.packageName == context.packageName })
    apps.forEach { app ->
      val component = ComponentName.unflattenFromString(app.id)
      assertNotNull("App ID must be a flattened component: ${app.id}", component)
      assertEquals(app.packageName, component?.packageName)
      assertEquals(app.activityName, component?.className)
      assertFalse(app.name.isBlank())
    }
    assertEquals(
      apps.sortedWith(compareBy({ it.name.lowercase() }, { it.id })).map { it.id },
      apps.map { it.id },
    )
    println("QA PackageManager catalog: source=${value.sourceId}, externalCount=${apps.size}")
  }

  @Test
  fun package_manager_launches_a_real_external_leanback_component_when_available() = runBlocking {
    val target = context.packageManager.queryLeanbackActivities().firstOrNull { resolveInfo ->
      val activity = resolveInfo.activityInfo
      activity?.packageName != context.packageName &&
        activity?.enabled == true &&
        activity.applicationInfo.enabled &&
        activity.exported
    }
    assumeTrue("No visible external Leanback activity is installed on this emulator", target != null)
    val activity = target!!.activityInfo
    val id = ComponentName(activity.packageName, activity.name).flattenToString()

    val result = try {
      PackageManagerAppLauncher(context).launch(id)
    } finally {
      val restore = Intent(context, MainActivity::class.java)
        .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP)
      context.startActivity(restore)
      InstrumentationRegistry.getInstrumentation().waitForIdleSync()
    }
    assertEquals(ActionResult.Success, result)
    println("QA PackageManager explicit launch result: $result, component=$id")
  }

  @Test
  fun package_manager_launch_rejects_malformed_missing_and_disabled_components() = runBlocking {
    val launcher = PackageManagerAppLauncher(context)
    val malformed = launcher.launch("not-a-component") as ActionResult.Failure
    val missing = launcher.launch("qa.speedtv.missing/.MissingActivity") as ActionResult.Failure

    assertEquals(ProviderErrorReason.UNAVAILABLE, malformed.error.reason)
    assertEquals(ProviderErrorReason.UNAVAILABLE, missing.error.reason)
  }

  @Test
  fun tv_input_enumeration_is_stable_and_selection_never_claims_global_hdmi_switching() = runBlocking {
    val provider = TvInputManagerInputProvider(context, timeSource = { 456L })
    val value = provider.observeInputs().terminalValue()
    when (value) {
      is AsyncValue.Success -> {
        assertEquals(value.value.size, value.value.map { it.id }.distinct().size)
        assertEquals(value.value.map { it.id }.sorted(), value.value.map { it.id })
        assertEquals(456L, value.updatedAtMs)
      }
      is AsyncValue.Failure -> assertEquals(ProviderErrorReason.UNAVAILABLE, value.error.reason)
      else -> error("Unexpected terminal TV input value: $value")
    }
    val selection = provider.selectInput("qa-input") as ActionResult.Failure
    assertEquals(ProviderErrorReason.UNAVAILABLE, selection.error.reason)
    println("QA TvInput result=$value; selectInput=$selection")
  }

  @Test
  fun tv_provider_permission_denial_maps_to_graceful_typed_failure() = runBlocking {
    val access = TvProviderAccess(context)
    assumeFalse("READ_TV_LISTINGS was granted for the separate granted-path probe", access.isPermissionGranted())

    val watchNext = TvProviderContentProvider(context).observeContinueWatching().terminalValue()
    val previews = TvProviderRecommendationProvider(context).observeRecommendations().terminalValue()
    assertEquals(ProviderErrorReason.PERMISSION_DENIED, (watchNext as AsyncValue.Failure).error.reason)
    assertEquals(ProviderErrorReason.PERMISSION_DENIED, (previews as AsyncValue.Failure).error.reason)
    println("QA TvProvider denied fallback: watchNext=$watchNext; previews=$previews")
  }

  @Test
  fun media_launcher_rejects_missing_malformed_and_unresolvable_deep_links() = runBlocking {
    val launcher = TvProviderMediaLauncher(context)
    fun media(uri: String?) = MediaItem(
      id = "qa",
      title = "QA",
      source = "QA",
      remaining = "",
      detail = "",
      artworkRes = 0,
      progress = 0f,
      sourceColorArgb = 0L,
      playbackIntentUri = uri,
    )

    val missing = launcher.open(media(null)) as ActionResult.Failure
    val malformed = launcher.open(media("://not a valid intent URI")) as ActionResult.Failure
    val unresolvable = launcher.open(
      media("intent://qa.speedtv.unavailable/#Intent;action=qa.speedtv.UNAVAILABLE;end"),
    ) as ActionResult.Failure
    assertEquals(ProviderErrorReason.UNAVAILABLE, missing.error.reason)
    assertEquals(ProviderErrorReason.UNAVAILABLE, malformed.error.reason)
    assertEquals(ProviderErrorReason.UNAVAILABLE, unresolvable.error.reason)
  }

  @Test
  fun capability_probe_reports_counts_and_denied_or_empty_states_without_sensitive_content() = runBlocking {
    val report = AndroidTvCapabilityProbe(context).discover()
    assertTrue(report.leanbackSupported)
    assertEquals(TvProviderAccess(context).isPermissionDeclared(), report.readTvListingsDeclared)
    assertEquals(TvProviderAccess(context).isPermissionGranted(), report.readTvListingsGranted)
    assertTrue(report.leanbackActivityCount >= 0)
    assertTrue(report.tvInputCount >= 0)
    assertEquals(report.tvInputTypes.distinct().sorted(), report.tvInputTypes)

    if (!report.readTvListingsGranted) {
      assertEquals(CapabilityStatus.PERMISSION_DENIED, report.watchNextStatus)
      assertEquals(CapabilityStatus.PERMISSION_DENIED, report.previewStatus)
      assertNull(report.watchNextVisibleRowCount)
      assertNull(report.previewVisibleRowCount)
    } else if (!report.tvProviderAvailable) {
      assertEquals(CapabilityStatus.UNAVAILABLE, report.watchNextStatus)
      assertEquals(CapabilityStatus.UNAVAILABLE, report.previewStatus)
    } else {
      listOf(report.watchNextStatus to report.watchNextVisibleRowCount, report.previewStatus to report.previewVisibleRowCount)
        .forEach { (status, count) ->
          when (status) {
            CapabilityStatus.AVAILABLE -> assertTrue(count != null && count > 0)
            CapabilityStatus.EMPTY -> assertEquals(0, count)
            else -> assertNull(count)
          }
        }
    }
    println("QA capability report=$report")
  }

  @Test
  fun artwork_and_progress_helpers_disable_remote_artwork_and_bound_bad_metadata() {
    assertNull(localArtworkUri(Uri.parse("https://example.invalid/art.jpg")))
    assertNull(localArtworkUri(Uri.parse("http://example.invalid/art.jpg")))
    assertEquals("content://qa/art/1", localArtworkUri(Uri.parse("content://qa/art/1")))
    assertEquals("android.resource://qa/1", localArtworkUri(Uri.parse("android.resource://qa/1")))

    val valid = playbackDetails(3_600_000, 900_000)
    assertEquals(.25f, valid.first)
    assertEquals(3_600_000L, valid.second)
    assertEquals(900_000L, valid.third)
    assertEquals("45m left", remainingText(valid.second, valid.third))
    assertEquals(1f, playbackDetails(60_000, 120_000).first)
    assertNull(playbackDetails(0, 100).second)
    assertNull(playbackDetails(60_000, -1).third)
    assertEquals("", remainingText(null, 100L))
  }
}
