package com.speedtv.launcher.runtime.data

import com.speedtv.launcher.runtime.domain.AsyncValue
import com.speedtv.launcher.runtime.domain.LayoutWriteResult
import com.speedtv.launcher.runtime.domain.ProviderError
import com.speedtv.launcher.runtime.domain.ProviderErrorReason
import com.speedtv.launcher.runtime.domain.WidgetLayout
import com.speedtv.launcher.runtime.domain.WidgetLayoutCapabilities
import com.speedtv.launcher.runtime.domain.WidgetLayoutProvider
import com.speedtv.launcher.runtime.domain.model.WidgetId
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.emptyFlow
import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class WidgetLayoutWriterTest {
  private data class Call(
    val orderedIds: List<WidgetId>,
    val expectedRevision: Long?,
  )

  private class ControlledProvider(
    private val handler: suspend (Call, Int) -> LayoutWriteResult,
  ) : WidgetLayoutProvider {
    val calls = mutableListOf<Call>()
    override fun observeLayout(): Flow<AsyncValue<WidgetLayout>> = emptyFlow()
    override fun capabilities(): Flow<WidgetLayoutCapabilities> = flowOf(WidgetLayoutCapabilities(canReorder = true))

    override suspend fun replaceLayout(
      orderedIds: List<WidgetId>,
      expectedRevision: Long?,
    ): LayoutWriteResult {
      val call = Call(orderedIds, expectedRevision)
      calls += call
      return handler(call, calls.size)
    }
  }

  private val a = listOf(WidgetId.WEATHER, WidgetId.PHOTO_GALLERY, WidgetId.MINI_CLOCK)
  private val b = listOf(WidgetId.PHOTO_GALLERY, WidgetId.WEATHER, WidgetId.MINI_CLOCK)
  private val c = listOf(WidgetId.MINI_CLOCK, WidgetId.PHOTO_GALLERY, WidgetId.WEATHER)

  @Test
  fun `drop bypass conflates queued drafts before the first write`() = runTest {
    val provider = ControlledProvider { _, callNumber -> LayoutWriteResult.Success(callNumber.toLong()) }
    val completions = mutableListOf<WidgetLayoutWriteCompletion>()
    val writer = WidgetLayoutWriter(provider, backgroundScope, debounceMs = 10_000L) { completions += it }

    writer.submit(WidgetLayoutWriteRequest(1L, a, expectedRevision = 0L))
    writer.submit(WidgetLayoutWriteRequest(2L, b, expectedRevision = 0L))
    writer.submit(WidgetLayoutWriteRequest(3L, c, expectedRevision = 0L, bypassDebounce = true))
    runCurrent()

    assertEquals(listOf(c), provider.calls.map { it.orderedIds })
    assertEquals(listOf(3L), completions.map { it.request.generation })
    assertEquals(LayoutWriteResult.Success(1L), completions.single().result)
    writer.cancel()
  }

  @Test
  fun `cancel after in flight draft finishes old transaction then writes newest restoration`() = runTest {
    val firstStarted = CompletableDeferred<Unit>()
    val releaseFirst = CompletableDeferred<Unit>()
    val provider = ControlledProvider { _, callNumber ->
      if (callNumber == 1) {
        firstStarted.complete(Unit)
        releaseFirst.await()
      }
      LayoutWriteResult.Success(callNumber.toLong())
    }
    val completions = mutableListOf<WidgetLayoutWriteCompletion>()
    val writer = WidgetLayoutWriter(provider, backgroundScope, debounceMs = 225L) { completions += it }

    writer.submit(1L, b, expectedRevision = 0L, bypassDebounce = true)
    runCurrent()
    firstStarted.await()
    writer.submit(2L, c, expectedRevision = 0L)
    writer.submit(3L, a, expectedRevision = 0L, bypassDebounce = true)
    runCurrent()
    assertEquals("Second write must wait for the in-flight transaction", 1, provider.calls.size)

    releaseFirst.complete(Unit)
    runCurrent()

    assertEquals(listOf(b, a), provider.calls.map { it.orderedIds })
    assertEquals(listOf(0L, 1L), provider.calls.map { it.expectedRevision })
    assertEquals(listOf(1L, 3L), completions.map { it.request.generation })
    writer.cancel()
  }

  @Test
  fun `move drafts wait for configured debounce while drop does not`() = runTest {
    val provider = ControlledProvider { _, _ -> LayoutWriteResult.Success(1L) }
    val writer = WidgetLayoutWriter(provider, backgroundScope, debounceMs = 225L)

    writer.submit(1L, a, expectedRevision = 0L)
    runCurrent()
    advanceTimeBy(224L)
    runCurrent()
    assertTrue(provider.calls.isEmpty())
    advanceTimeBy(1L)
    runCurrent()
    assertEquals(listOf(a), provider.calls.map { it.orderedIds })

    writer.submit(2L, b, expectedRevision = 1L, bypassDebounce = true)
    runCurrent()
    assertEquals(listOf(a, b), provider.calls.map { it.orderedIds })
    writer.cancel()
  }

  @Test
  fun `provider failure is acknowledged without retrying or dropping the newest intent`() = runTest {
    val failure = LayoutWriteResult.Failure(ProviderError(ProviderErrorReason.CONFLICT, "QA conflict"))
    val provider = ControlledProvider { _, callNumber ->
      if (callNumber == 1) failure else LayoutWriteResult.Success(9L)
    }
    val completions = mutableListOf<WidgetLayoutWriteCompletion>()
    val writer = WidgetLayoutWriter(provider, backgroundScope, debounceMs = 0L) { completions += it }

    writer.submit(1L, a, expectedRevision = 4L, bypassDebounce = true)
    runCurrent()
    writer.submit(2L, b, expectedRevision = 4L, bypassDebounce = true)
    runCurrent()

    assertEquals(listOf(failure, LayoutWriteResult.Success(9L)), completions.map { it.result })
    assertEquals(listOf(1L, 2L), completions.map { it.request.generation })
    writer.cancel()
  }

  @Test
  fun `invalid generation and debounce are rejected eagerly`() = runTest {
    assertThrows(IllegalArgumentException::class.java) {
      WidgetLayoutWriter(ControlledProvider { _, _ -> LayoutWriteResult.Success(1L) }, backgroundScope, debounceMs = -1L)
    }
    val writer = WidgetLayoutWriter(ControlledProvider { _, _ -> LayoutWriteResult.Success(1L) }, backgroundScope)
    assertThrows(IllegalArgumentException::class.java) {
      writer.submit(WidgetLayoutWriteRequest(-1L, a))
    }
    writer.cancel()
  }
}
