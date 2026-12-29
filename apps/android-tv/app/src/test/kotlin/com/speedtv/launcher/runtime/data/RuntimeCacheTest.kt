package com.speedtv.launcher.runtime.data

import com.speedtv.launcher.runtime.domain.AsyncValue
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class RuntimeCacheTest {
  @Test
  fun `last success is returned as stale with original source and timestamp`() {
    val cache = RuntimeCache()
    cache.put(
      "watch-next",
      AsyncValue.Success(value = listOf("one", "two"), sourceId = "fixture", updatedAtMs = 1234L),
    )

    val stale = cache.stale<List<String>>("watch-next")
    assertEquals(listOf("one", "two"), stale?.value)
    assertEquals("fixture", stale?.sourceId)
    assertEquals(1234L, stale?.updatedAtMs)
    assertTrue(stale?.isStale == true)
  }

  @Test
  fun `successful refresh replaces cached value and per key clear preserves siblings`() {
    val cache = RuntimeCache()
    cache.put("watch-next", AsyncValue.Success(listOf("old"), "source-a", 1L))
    cache.put("apps", AsyncValue.Success(listOf("app"), "source-b", 2L))
    cache.put("watch-next", AsyncValue.Success(listOf("new"), "source-c", 3L))

    assertEquals(listOf("new"), cache.stale<List<String>>("watch-next")?.value)
    assertEquals("source-c", cache.stale<List<String>>("watch-next")?.sourceId)
    cache.clear("watch-next")
    assertNull(cache.stale<List<String>>("watch-next"))
    assertEquals(listOf("app"), cache.stale<List<String>>("apps")?.value)
  }

  @Test
  fun `missing and fully cleared cache never fabricate real data`() {
    val cache = RuntimeCache()
    assertNull(cache.stale<List<String>>("missing"))
    cache.put("watch-next", AsyncValue.Success(emptyList<String>(), "fixture", 1L))
    assertFalse(cache.stale<List<String>>("watch-next")?.value?.isNotEmpty() == true)

    cache.clear()
    assertNull(cache.stale<List<String>>("watch-next"))
  }
}
