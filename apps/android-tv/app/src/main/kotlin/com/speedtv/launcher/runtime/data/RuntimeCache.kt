package com.speedtv.launcher.runtime.data

import com.speedtv.launcher.runtime.domain.AsyncValue
import java.util.concurrent.ConcurrentHashMap

/** Process-local, last-success cache. Provider data is never written to the configuration DB. */
class RuntimeCache {
  private data class Entry(
    val value: Any?,
    val sourceId: String,
    val updatedAtMs: Long,
  )

  private val entries = ConcurrentHashMap<String, Entry>()

  @Suppress("UNCHECKED_CAST")
  fun <T> stale(key: String): AsyncValue.Success<T>? = entries[key]?.let {
    AsyncValue.Success(it.value as T, it.sourceId, it.updatedAtMs, isStale = true)
  }

  fun <T> put(key: String, success: AsyncValue.Success<T>) {
    entries[key] = Entry(success.value, success.sourceId, success.updatedAtMs)
  }

  fun clear() = entries.clear()
  fun clear(key: String) { entries.remove(key) }
}
