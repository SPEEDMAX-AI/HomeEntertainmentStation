package com.speedtv.launcher.runtime.data.local

import com.speedtv.launcher.runtime.domain.AsyncValue
import com.speedtv.launcher.runtime.domain.LayoutWriteResult
import com.speedtv.launcher.runtime.domain.ProviderErrorReason
import com.speedtv.launcher.runtime.domain.WidgetLayout
import com.speedtv.launcher.runtime.domain.model.WidgetId
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class LocalMockWidgetLayoutProviderTest {
  @Test
  fun `capability off rejects writes and leaves observed layout untouched`() = runTest {
    val provider = LocalMockWidgetLayoutProvider(
      initialOrderedIds = listOf(WidgetId.WEATHER),
      initialRevision = 4L,
      canReorder = false,
      timeSource = { 10L },
    )

    assertFalse(provider.capabilities().first().canReorder)
    val result = provider.replaceLayout(listOf(WidgetId.GROK), 4L)
    assertEquals(ProviderErrorReason.UNAVAILABLE, (result as LayoutWriteResult.Failure).error.reason)
    val layout = (provider.observeLayout().first() as AsyncValue.Success).value
    assertEquals(WidgetLayout(listOf(WidgetId.WEATHER), 4L), layout)
  }

  @Test
  fun `successful replacement emits order and revision before stale conflict`() = runTest {
    val provider = LocalMockWidgetLayoutProvider(
      initialOrderedIds = listOf(WidgetId.WEATHER, WidgetId.PHOTO_GALLERY),
      timeSource = { 20L },
    )
    assertTrue(provider.capabilities().first().canReorder)

    assertEquals(
      LayoutWriteResult.Success(1L),
      provider.replaceLayout(listOf(WidgetId.PHOTO_GALLERY, WidgetId.WEATHER), 0L),
    )
    val success = provider.observeLayout().first() as AsyncValue.Success
    assertEquals(WidgetLayout(listOf(WidgetId.PHOTO_GALLERY, WidgetId.WEATHER), 1L), success.value)
    assertEquals(20L, success.updatedAtMs)

    val conflict = provider.replaceLayout(listOf(WidgetId.GROK), 0L)
    assertEquals(ProviderErrorReason.CONFLICT, (conflict as LayoutWriteResult.Failure).error.reason)
    assertEquals(success.value, (provider.observeLayout().first() as AsyncValue.Success).value)
  }

  @Test
  fun `duplicates and excess widgets are malformed and cannot advance revision`() = runTest {
    val provider = LocalMockWidgetLayoutProvider()
    val duplicate = provider.replaceLayout(listOf(WidgetId.WEATHER, WidgetId.WEATHER), 0L)
    val excess = provider.replaceLayout(WidgetId.entries + WidgetId.WEATHER, 0L)

    assertEquals(ProviderErrorReason.MALFORMED_DATA, (duplicate as LayoutWriteResult.Failure).error.reason)
    assertEquals(ProviderErrorReason.MALFORMED_DATA, (excess as LayoutWriteResult.Failure).error.reason)
    assertEquals(WidgetLayout(emptyList(), 0L), (provider.observeLayout().first() as AsyncValue.Success).value)
  }
}
