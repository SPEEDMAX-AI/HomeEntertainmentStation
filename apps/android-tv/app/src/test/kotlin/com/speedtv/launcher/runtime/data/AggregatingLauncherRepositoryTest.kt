package com.speedtv.launcher.runtime.data

import com.speedtv.launcher.runtime.data.local.LocalMockWidgetLayoutProvider
import com.speedtv.launcher.runtime.domain.AsyncValue
import com.speedtv.launcher.runtime.domain.LauncherSnapshot
import com.speedtv.launcher.runtime.domain.ProviderDescriptor
import com.speedtv.launcher.runtime.domain.ProviderError
import com.speedtv.launcher.runtime.domain.ProviderErrorReason
import com.speedtv.launcher.runtime.domain.RuntimeFeatureFlags
import com.speedtv.launcher.runtime.domain.RuntimeProvider
import com.speedtv.launcher.runtime.domain.SourceMode
import com.speedtv.launcher.runtime.domain.model.AppIconModel
import com.speedtv.launcher.runtime.domain.model.Brand
import com.speedtv.launcher.runtime.domain.model.LauncherApp
import com.speedtv.launcher.runtime.domain.model.MediaItem
import com.speedtv.launcher.runtime.domain.model.MediaKind
import com.speedtv.launcher.runtime.domain.model.WatchNextType
import com.speedtv.launcher.runtime.domain.providers.AppCatalog
import com.speedtv.launcher.runtime.domain.providers.ContentProvider
import com.speedtv.launcher.runtime.domain.providers.RecommendationProvider
import kotlinx.coroutines.TimeoutCancellationException
import kotlinx.coroutines.awaitCancellation
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.take
import kotlinx.coroutines.flow.toList
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.withTimeout
import kotlinx.coroutines.withTimeoutOrNull
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test

class AggregatingLauncherRepositoryTest {
  private class FakeContentProvider(
    id: String,
    priority: Int,
    isMock: Boolean = false,
    private val flow: Flow<AsyncValue<List<MediaItem>>>,
  ) : ContentProvider {
    override val descriptor = ProviderDescriptor(id, priority, "Content $id", isMock)
    override fun observeContinueWatching(): Flow<AsyncValue<List<MediaItem>>> = flow
  }

  private class FakeRecommendationProvider(
    id: String,
    priority: Int,
    isMock: Boolean = false,
    private val flow: Flow<AsyncValue<List<MediaItem>>>,
  ) : RecommendationProvider {
    override val descriptor = ProviderDescriptor(id, priority, "Recommendations $id", isMock)
    override fun observeRecommendations(): Flow<AsyncValue<List<MediaItem>>> = flow
  }

  private class FakeAppCatalog(
    id: String,
    priority: Int,
    isMock: Boolean = false,
    private val flow: Flow<AsyncValue<List<LauncherApp>>>,
  ) : AppCatalog {
    override val descriptor = ProviderDescriptor(id, priority, "Apps $id", isMock)
    override fun observeApps(): Flow<AsyncValue<List<LauncherApp>>> = flow
  }

  private fun media(
    id: String,
    title: String = id,
    type: WatchNextType? = null,
    engagement: Long? = null,
    channel: Long? = null,
    weight: Int? = null,
    kind: MediaKind = MediaKind.CONTINUE_WATCHING,
  ) = MediaItem(
    id = id,
    title = title,
    source = "QA",
    remaining = "",
    detail = "",
    artworkRes = 0,
    progress = 0f,
    sourceColorArgb = 0L,
    kind = kind,
    watchNextType = type,
    lastEngagementTimeMs = engagement,
    channelId = channel,
    programWeight = weight,
  )

  private fun app(id: String, name: String) = LauncherApp(
    id = id,
    name = name,
    icon = AppIconModel.BrandMark(Brand.NETFLIX),
    brandColorArgb = 0L,
  )

  private fun success(id: String, items: List<MediaItem>, at: Long = 1L, stale: Boolean = false) =
    AsyncValue.Success(items, id, at, stale)

  private fun appSuccess(id: String, items: List<LauncherApp>, at: Long = 1L) =
    AsyncValue.Success(items, id, at)

  private fun repository(
    providers: List<RuntimeProvider>,
    mode: SourceMode = SourceMode.SYSTEM_ONLY,
    cache: RuntimeCache = RuntimeCache(),
  ) = AggregatingLauncherRepository(
    registry = DefaultProviderRegistry(providers),
    layoutProvider = LocalMockWidgetLayoutProvider(),
    flags = RuntimeFeatureFlags(sourceMode = mode, providerQueryTimeoutMs = 25L),
    cache = cache,
    timeSource = { 999L },
  )

  @Test
  fun `dedupe happens before ranking and highest priority provider wins stable id`() = runTest {
    val high = FakeContentProvider(
      "high",
      1,
      flow = flowOf(success("high", listOf(media("shared", "HIGH", WatchNextType.CONTINUE, 10L)))),
    )
    val low = FakeContentProvider(
      "low",
      2,
      flow = flowOf(success("low", listOf(
        media("shared", "LOW", WatchNextType.NEXT, 999L),
        media("low-only", "Low only"),
      ))),
    )

    val value = repository(listOf(low, high)).observeSnapshot().first().continueWatching as AsyncValue.Success
    assertEquals(listOf("shared", "low-only"), value.value.map { it.id })
    assertEquals("HIGH", value.value.first().title)
    assertEquals(WatchNextType.CONTINUE, value.value.first().watchNextType)
    assertEquals("high+low", value.sourceId)
  }

  @Test
  fun `watch next ranking is explicit deterministic and keeps all rows for horizontal scrolling`() = runTest {
    val items = listOf(
      media("watchlist", type = WatchNextType.WATCHLIST, engagement = 1000L),
      media("new-old", type = WatchNextType.NEW, engagement = 10L),
      media("next", type = WatchNextType.NEXT, engagement = 10L),
      media("continue-old", type = WatchNextType.CONTINUE, engagement = 10L),
      media("continue-new", type = WatchNextType.CONTINUE, engagement = 20L),
      media("new-new", type = WatchNextType.NEW, engagement = 20L),
    )
    val provider = FakeContentProvider("real", 1, flow = flowOf(success("real", items)))

    val first = repository(listOf(provider)).observeSnapshot().first().continueWatching as AsyncValue.Success
    val second = repository(listOf(provider)).observeSnapshot().first().continueWatching as AsyncValue.Success
    assertEquals(
      listOf("continue-new", "continue-old", "next", "new-new", "new-old", "watchlist"),
      first.value.map { it.id },
    )
    assertEquals(first.value, second.value)
  }

  @Test
  fun `mock watch next keeps v1 order while real apps use localized label and component order`() = runTest {
    val mockMedia = listOf(
      media("mock-4", type = WatchNextType.CONTINUE),
      media("mock-3", type = WatchNextType.NEW),
      media("mock-2"),
      media("mock-1"),
    )
    val mockContent = FakeContentProvider("mock", 1000, isMock = true, flow = flowOf(success("mock", mockMedia)))
    val apps = FakeAppCatalog(
      "real-apps",
      1,
      flow = flowOf(appSuccess("real-apps", listOf(app("pkg/z", "zebra"), app("pkg/b", "Alpha"), app("pkg/a", "alpha")))),
    )

    val snapshot = repository(listOf(mockContent, apps), SourceMode.MOCK_ONLY).observeSnapshot().first()
    assertEquals(mockMedia.map { it.id }, (snapshot.continueWatching as AsyncValue.Success).value.map { it.id })
    // MOCK_ONLY has no mock app provider in this fixture, so the real catalog remains the complete fallback section.
    assertEquals(listOf("pkg/a", "pkg/b", "pkg/z"), (snapshot.apps as AsyncValue.Success).value.map { it.id })
  }

  @Test
  fun `recommendations use provider priority channel weight and id and keep all rows`() = runTest {
    fun recommendation(id: String, channel: Long, weight: Int) = media(
      id,
      channel = channel,
      weight = weight,
      kind = MediaKind.RECOMMENDATION,
    )
    val high = FakeRecommendationProvider(
      "high",
      1,
      flow = flowOf(success("high", listOf(
        recommendation("h2", 2L, 1),
        recommendation("h1b", 1L, 2),
        recommendation("h1a", 1L, 2),
      ))),
    )
    val low = FakeRecommendationProvider(
      "low",
      2,
      flow = flowOf(success("low", listOf(recommendation("low-1", 0L, 0), recommendation("low-2", 0L, 1)))),
    )

    val value = repository(listOf(low, high)).observeSnapshot().first().recommendations as AsyncValue.Success
    assertEquals(listOf("h1a", "h1b", "h2", "low-1", "low-2"), value.value.map { it.id })
    assertTrue(value.value.all { it.kind == MediaKind.RECOMMENDATION })
  }

  @Test
  fun `mock_section_only_replaces_failed_real_sources_and_never_hides_a_real_empty_section`() = runTest {
    val mocks = listOf(media("mock-1"), media("mock-2"), media("mock-3"), media("mock-4"))
    val mock = FakeContentProvider("mock", 1000, isMock = true, flow = flowOf(success("mock", mocks)))
    val denied = FakeContentProvider(
      "denied",
      1,
      flow = flowOf(AsyncValue.Failure(ProviderError(ProviderErrorReason.PERMISSION_DENIED))),
    )
    val empty = FakeContentProvider("empty", 1, flow = flowOf(success("empty", emptyList())))
    val partial = FakeContentProvider("real", 1, flow = flowOf(success("real", listOf(media("real-1")))))

    val deniedValue = repository(listOf(mock, denied), SourceMode.SYSTEM_WITH_MOCK_FALLBACK)
      .observeSnapshot().first().continueWatching as AsyncValue.Success
    assertEquals(mocks, deniedValue.value)
    assertEquals("mock", deniedValue.sourceId)

    // A real source that answered with zero items is the truth; sample rows must not replace it.
    val emptyValue = repository(listOf(mock, empty), SourceMode.SYSTEM_WITH_MOCK_FALLBACK)
      .observeSnapshot().first().continueWatching as AsyncValue.Success
    assertEquals(emptyList<MediaItem>(), emptyValue.value)
    assertEquals("empty", emptyValue.sourceId)

    val realValue = repository(listOf(mock, partial), SourceMode.SYSTEM_WITH_MOCK_FALLBACK)
      .observeSnapshot().first().continueWatching as AsyncValue.Success
    assertEquals(listOf("real-1"), realValue.value.map { it.id })
    assertFalse(realValue.value.any { it.id.startsWith("mock-") })
    assertEquals("real", realValue.sourceId)
  }

  @Test
  fun `system only exposes_real_empty_and_mock_only_ignores_real_content`() = runTest {
    val mocks = listOf(media("mock-1"), media("mock-2"))
    val mock = FakeContentProvider("mock", 1000, isMock = true, flow = flowOf(success("mock", mocks)))
    val empty = FakeContentProvider("empty", 1, flow = flowOf(success("empty", emptyList())))

    val system = repository(listOf(mock, empty), SourceMode.SYSTEM_ONLY).observeSnapshot().first().continueWatching as AsyncValue.Success
    assertEquals(emptyList<MediaItem>(), system.value)
    assertEquals("empty", system.sourceId)

    val real = FakeContentProvider("real", 1, flow = flowOf(success("real", listOf(media("real")))))
    val mockOnly = repository(listOf(mock, real), SourceMode.MOCK_ONLY).observeSnapshot().first().continueWatching as AsyncValue.Success
    assertEquals(mocks, mockOnly.value)
    assertEquals("mock", mockOnly.sourceId)
  }

  @Test
  fun `one_throwing_provider_does_not_cancel_healthy_sections`() = runTest {
    val broken = FakeContentProvider("broken", 1, flow = flow { error("QA provider crash") })
    val healthyApps = FakeAppCatalog(
      "apps",
      1,
      flow = flowOf(appSuccess("apps", listOf(app("pkg/healthy", "Healthy")))),
    )

    val snapshot: LauncherSnapshot = repository(listOf(broken, healthyApps)).observeSnapshot().first()
    assertEquals(listOf("pkg/healthy"), (snapshot.apps as AsyncValue.Success).value.map { it.id })
    val failure = snapshot.continueWatching as AsyncValue.Failure
    assertEquals(ProviderErrorReason.UNKNOWN, failure.error.reason)
    assertEquals(emptyList<MediaItem>(), (snapshot.recommendations as AsyncValue.Success).value)
  }

  @Test
  fun `one_timed_out_provider_does_not_block_healthy_sections_indefinitely`() = runTest {
    val timeout = FakeContentProvider(
      "timeout",
      1,
      flow = flow {
        withTimeout(25L) { awaitCancellation() }
      },
    )
    val healthyApps = FakeAppCatalog(
      "apps",
      1,
      flow = flowOf(appSuccess("apps", listOf(app("pkg/healthy", "Healthy")))),
    )

    val snapshot = try {
      withTimeoutOrNull(1_000L) { repository(listOf(timeout, healthyApps)).observeSnapshot().first() }
    } catch (_: TimeoutCancellationException) {
      null
    }
    assertNotNull("A timed-out provider must become a typed failure while apps remain observable", snapshot)
    assertEquals(listOf("pkg/healthy"), (snapshot?.apps as? AsyncValue.Success)?.value?.map { it.id })
    assertEquals(ProviderErrorReason.TIMEOUT, ((snapshot?.continueWatching) as? AsyncValue.Failure)?.error?.reason)
  }

  @Test
  fun `refresh_failure_retains_last_success_as_stale_with_original_source_timestamp`() = runTest {
    val items = listOf(media("cached"))
    val provider = FakeContentProvider(
      "real",
      1,
      flow = flowOf(
        success("real", items, at = 123L),
        AsyncValue.Failure(ProviderError(ProviderErrorReason.OFFLINE), previous = items),
      ),
    )

    val values = repository(listOf(provider)).observeSnapshot()
      .map { it.continueWatching }
      .take(2)
      .toList()
    val fresh = values[0] as AsyncValue.Success
    val stale = values[1] as AsyncValue.Success
    assertFalse(fresh.isStale)
    assertTrue(stale.isStale)
    assertEquals(items, stale.value)
    assertEquals("real", stale.sourceId)
    assertEquals(123L, stale.updatedAtMs)
  }
}
