package com.speedtv.launcher.data

import org.junit.Assert.assertEquals
import org.junit.Test

class WidgetPreferenceCodecTest {
  @Test
  fun `null empty and unknown values decode to no widgets`() {
    assertEquals(emptyList<WidgetId>(), decodeEnabledWidgetIds(null))
    assertEquals(emptyList<WidgetId>(), decodeEnabledWidgetIds(""))
    assertEquals(emptyList<WidgetId>(), decodeEnabledWidgetIds("removed-widget,another-unknown"))
  }

  @Test
  fun `codec preserves encoded order rather than enum order`() {
    val expected = listOf(
      WidgetId.PHOTO_GALLERY,
      WidgetId.MINI_MUSIC,
      WidgetId.WEATHER,
      WidgetId.MINI_CLOCK,
    )
    val raw = expected.joinToString(",") { it.storageKey }
    assertEquals(expected, decodeEnabledWidgetIds(raw))
  }

  @Test
  fun `codec drops unknown values and duplicates without reordering valid IDs`() {
    val raw = listOf(
      WidgetId.MINI_DATE.storageKey,
      "not-a-widget",
      WidgetId.WEATHER.storageKey,
      WidgetId.MINI_DATE.storageKey,
      WidgetId.PHOTO_GALLERY.storageKey,
      WidgetId.WEATHER.storageKey,
    ).joinToString(",")
    assertEquals(
      listOf(WidgetId.MINI_DATE, WidgetId.WEATHER, WidgetId.PHOTO_GALLERY),
      decodeEnabledWidgetIds(raw),
    )
  }

  @Test
  fun `every stable storage key round trips`() {
    WidgetId.entries.forEach { id ->
      assertEquals(listOf(id), decodeEnabledWidgetIds(id.storageKey))
    }
  }
}
