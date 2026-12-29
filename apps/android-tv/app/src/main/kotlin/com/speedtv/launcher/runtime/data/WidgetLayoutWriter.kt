package com.speedtv.launcher.runtime.data

import com.speedtv.launcher.runtime.domain.LayoutWriteResult
import com.speedtv.launcher.runtime.domain.WidgetLayoutProvider
import com.speedtv.launcher.runtime.domain.model.WidgetId
import com.speedtv.launcher.runtime.domain.toProviderError
import java.util.concurrent.atomic.AtomicReference
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.withTimeoutOrNull

data class WidgetLayoutWriteRequest(
  val generation: Long,
  val orderedIds: List<WidgetId>,
  val expectedRevision: Long? = null,
  val bypassDebounce: Boolean = false,
)

data class WidgetLayoutWriteCompletion(
  val request: WidgetLayoutWriteRequest,
  val result: LayoutWriteResult,
)

/**
 * A single latest-intent writer owned by a caller's structured scope. Intermediate drafts may be
 * discarded; an in-flight transaction always finishes before the newest queued request is written.
 */
class WidgetLayoutWriter(
  private val provider: WidgetLayoutProvider,
  scope: CoroutineScope,
  private val debounceMs: Long = 225L,
  private val onCompletion: suspend (WidgetLayoutWriteCompletion) -> Unit = {},
) {
  constructor(
    ownerScope: CoroutineScope,
    provider: WidgetLayoutProvider,
    debounceMs: Long = 225L,
    onCompletion: suspend (WidgetLayoutWriteCompletion) -> Unit = {},
  ) : this(provider, ownerScope, debounceMs, onCompletion)

  private val requests = Channel<WidgetLayoutWriteRequest>(Channel.UNLIMITED)
  private val latest = AtomicReference<WidgetLayoutWriteRequest?>()

  init {
    require(debounceMs >= 0L) { "Debounce must not be negative" }
  }

  private val worker = scope.launch {
    var previousBaseRevision: Long? = null
    var previousCommittedRevision: Long? = null
    while (isActive) {
      val first = requests.receiveCatching().getOrNull() ?: break
      val request = newestRequest(first)
      val chainedRevision = previousCommittedRevision
      val expectedRevision = if (chainedRevision != null && request.expectedRevision == previousBaseRevision) {
        chainedRevision
      } else {
        request.expectedRevision
      }
      val result = try {
        provider.replaceLayout(request.orderedIds, expectedRevision)
      } catch (cancellation: CancellationException) {
        throw cancellation
      } catch (error: Exception) {
        LayoutWriteResult.Failure(error.toProviderError())
      }
      previousBaseRevision = request.expectedRevision
      if (result is LayoutWriteResult.Success) previousCommittedRevision = result.newRevision
      onCompletion(WidgetLayoutWriteCompletion(request, result))
    }
  }

  fun submit(request: WidgetLayoutWriteRequest) {
    require(request.generation >= 0L) { "Generation must not be negative" }
    synchronized(latest) {
      val current = latest.get()
      if (current == null || request.generation >= current.generation) latest.set(request)
    }
    requests.trySend(request)
  }

  fun submit(
    generation: Long,
    orderedIds: List<WidgetId>,
    expectedRevision: Long?,
    bypassDebounce: Boolean = false,
  ) = submit(WidgetLayoutWriteRequest(generation, orderedIds, expectedRevision, bypassDebounce))

  /** Re-sends the latest intent without debounce, used by drop/cancel/retry/STOP. */
  fun flushLatest() {
    latest.get()?.let { submit(it.copy(bypassDebounce = true)) }
  }

  /** Allows the newest queued intent to finish, then stops accepting requests. */
  fun close() {
    requests.close()
  }

  fun cancel() {
    requests.close()
    worker.cancel()
  }

  private suspend fun newestRequest(first: WidgetLayoutWriteRequest): WidgetLayoutWriteRequest {
    var newest = first
    while (!newest.bypassDebounce && debounceMs > 0L) {
      val next = withTimeoutOrNull(debounceMs) { requests.receiveCatching().getOrNull() } ?: break
      if (next.generation >= newest.generation) newest = next
    }
    while (true) {
      val next = requests.tryReceive().getOrNull() ?: break
      if (next.generation >= newest.generation) newest = next
    }
    return newest
  }
}
