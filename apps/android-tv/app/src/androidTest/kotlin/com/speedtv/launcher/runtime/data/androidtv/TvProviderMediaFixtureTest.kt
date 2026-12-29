package com.speedtv.launcher.runtime.data.androidtv

import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import androidx.test.core.app.ApplicationProvider
import androidx.test.platform.app.InstrumentationRegistry
import androidx.tvprovider.media.tv.PreviewProgram
import androidx.tvprovider.media.tv.TvContractCompat
import androidx.tvprovider.media.tv.WatchNextProgram
import com.speedtv.launcher.MainActivity
import com.speedtv.launcher.runtime.data.AggregatingLauncherRepository
import com.speedtv.launcher.runtime.data.DefaultProviderRegistry
import com.speedtv.launcher.runtime.data.RuntimeCache
import com.speedtv.launcher.runtime.data.local.LocalMockWidgetLayoutProvider
import com.speedtv.launcher.runtime.domain.ActionResult
import com.speedtv.launcher.runtime.domain.AsyncValue
import com.speedtv.launcher.runtime.domain.RuntimeFeatureFlags
import com.speedtv.launcher.runtime.domain.SourceMode
import com.speedtv.launcher.runtime.domain.model.MediaKind
import com.speedtv.launcher.runtime.domain.model.WatchNextType
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Before
import org.junit.Test

/** Reads the separate artifacts/qa/media-fixture APK; Speed TV and this test never publish rows. */
class TvProviderMediaFixtureTest {
  private val targetContext = ApplicationProvider.getApplicationContext<Context>()

  @Before
  fun requireExternalFixtureAndGrant() {
    assumeTrue("Watch Next requires API 26+", Build.VERSION.SDK_INT >= 26)
    assumeTrue("TvProvider is absent", targetContext.packageManager.resolveTvProvider() != null)
    assumeTrue(
      "Grant Speed TV READ_TV_LISTINGS for the separate real-read QA run",
      TvProviderAccess(targetContext).isPermissionGranted(),
    )
    val fixtureInstalled = try {
      targetContext.packageManager.getPackageInfo(FIXTURE_PACKAGE, 0)
      true
    } catch (_: PackageManager.NameNotFoundException) {
      false
    }
    assumeTrue("Install and launch artifacts/qa/media-fixture before this real-read test", fixtureInstalled)
  }

  private fun ownWatchRows(): Map<String, WatchNextProgram> {
    val result = mutableMapOf<String, WatchNextProgram>()
    targetContext.contentResolver.query(
      TvContractCompat.WatchNextPrograms.CONTENT_URI,
      WatchNextProgram.PROJECTION,
      null,
      null,
      null,
    )?.use { cursor ->
      while (cursor.moveToNext()) {
        val program = WatchNextProgram.fromCursor(cursor)
        if (program.packageName == FIXTURE_PACKAGE && program.internalProviderId?.startsWith("qa-m2-") == true) {
          result[program.internalProviderId] = program
        }
      }
    }
    return result
  }

  private fun ownPreviewRows(): Map<String, PreviewProgram> {
    val result = mutableMapOf<String, PreviewProgram>()
    targetContext.contentResolver.query(
      TvContractCompat.PreviewPrograms.CONTENT_URI,
      PreviewProgram.PROJECTION,
      null,
      null,
      null,
    )?.use { cursor ->
      while (cursor.moveToNext()) {
        val program = PreviewProgram.fromCursor(cursor)
        if (program.packageName == FIXTURE_PACKAGE && program.internalProviderId?.startsWith("qa-m2-rec-") == true) {
          result[program.internalProviderId] = program
        }
      }
    }
    return result
  }

  @Test
  fun speed_tv_reads_ranks_and_opens_external_fixture_without_modifying_source_rows() = runBlocking {
    val expectedWatchKeys = setOf("qa-m2-continue-old", "qa-m2-continue-new", "qa-m2-next", "qa-m2-new", "qa-m2-watchlist")
    val expectedPreviewKeys = (1..5).map { "qa-m2-rec-$it" }.toSet()
    val beforeWatch = ownWatchRows()
    val beforePreview = ownPreviewRows()
    assertEquals("Launch the external fixture to publish its five Watch Next rows", expectedWatchKeys, beforeWatch.keys)
    assertEquals("Launch the external fixture to publish its five preview rows", expectedPreviewKeys, beforePreview.keys)

    val watchReader = TvProviderContentProvider(targetContext, timeSource = { 777L })
    val recommendationReader = TvProviderRecommendationProvider(targetContext, timeSource = { 777L })
    val repository = AggregatingLauncherRepository(
      registry = DefaultProviderRegistry(watchReader, recommendationReader),
      layoutProvider = LocalMockWidgetLayoutProvider(),
      flags = RuntimeFeatureFlags(sourceMode = SourceMode.SYSTEM_ONLY),
      cache = RuntimeCache(),
      timeSource = { 777L },
    )
    val snapshot = repository.observeSnapshot().first {
      it.continueWatching !is AsyncValue.Loading && it.continueWatching != AsyncValue.NotLoaded &&
        it.recommendations !is AsyncValue.Loading && it.recommendations != AsyncValue.NotLoaded
    }
    val watchNext = snapshot.continueWatching
    val recommendations = snapshot.recommendations
    assertTrue("Real Watch Next fixture read failed: $watchNext", watchNext is AsyncValue.Success)
    assertTrue("Real preview fixture read failed: $recommendations", recommendations is AsyncValue.Success)
    watchNext as AsyncValue.Success
    recommendations as AsyncValue.Success
    val foreignRows = (watchNext.value + recommendations.value).filterNot { it.sourcePackageName == FIXTURE_PACKAGE }
    assumeTrue("Other searchable apps make exact fixture ranking non-deterministic: ${foreignRows.size}", foreignRows.isEmpty())

    assertEquals(
      listOf("QA Continue New", "QA Continue Old", "QA Next", "QA New"),
      watchNext.value.map { it.title },
    )
    assertEquals(
      listOf(WatchNextType.CONTINUE, WatchNextType.CONTINUE, WatchNextType.NEXT, WatchNextType.NEW),
      watchNext.value.map { it.watchNextType },
    )
    assertTrue(watchNext.value.all { it.sourceProviderId == TvProviderContentProvider.SOURCE_ID })
    assertTrue(watchNext.value.all { it.artworkUri?.startsWith("android.resource://") == true })
    assertTrue(watchNext.value.all { it.progress == .25f })
    assertEquals(777L, watchNext.updatedAtMs)

    assertEquals(listOf("QA Rec 1", "QA Rec 2", "QA Rec 3", "QA Rec 4"), recommendations.value.map { it.title })
    assertTrue(recommendations.value.all { it.kind == MediaKind.RECOMMENDATION })
    assertTrue(recommendations.value.all { it.sourceProviderId == TvProviderRecommendationProvider.SOURCE_ID })
    assertTrue(recommendations.value.all { it.sourcePackageName == FIXTURE_PACKAGE })

    val opened = try {
      TvProviderMediaLauncher(targetContext).open(watchNext.value.first())
    } finally {
      targetContext.startActivity(
        Intent(targetContext, MainActivity::class.java)
          .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP),
      )
      InstrumentationRegistry.getInstrumentation().waitForIdleSync()
    }
    assertEquals(ActionResult.Success, opened)

    val afterWatch = ownWatchRows()
    val afterPreview = ownPreviewRows()
    assertEquals(beforeWatch.keys, afterWatch.keys)
    assertEquals(beforePreview.keys, afterPreview.keys)
    assertEquals(
      beforeWatch.mapValues { it.value.title to it.value.lastEngagementTimeUtcMillis },
      afterWatch.mapValues { it.value.title to it.value.lastEngagementTimeUtcMillis },
    )
    assertEquals(
      beforePreview.mapValues { it.value.title to it.value.weight },
      afterPreview.mapValues { it.value.title to it.value.weight },
    )
    println(
      "QA external TvProvider fixture: watchNext=${watchNext.value.map { it.title }}, " +
        "recommendations=${recommendations.value.map { it.title }}, launch=$opened",
    )
  }

  private companion object {
    const val FIXTURE_PACKAGE = "com.speedtv.qa.mediafixture"
  }
}
