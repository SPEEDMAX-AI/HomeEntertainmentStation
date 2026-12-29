package com.speedtv.launcher.runtime.data.config

import com.speedtv.launcher.runtime.data.config.ConfigSanitizer.toDomain
import com.speedtv.launcher.runtime.domain.model.WallpaperId
import com.speedtv.launcher.runtime.domain.model.WidgetId
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Test

class ConfigSanitizerTest {
  @Test
  fun `wallpaper accepts every stable key and falls back to Spectrum for corruption`() {
    WallpaperId.entries.forEach { id ->
      assertEquals(id, ConfigSanitizer.wallpaper(id.storageKey))
    }
    assertEquals(WallpaperId.SPECTRUM, ConfigSanitizer.wallpaper(null))
    assertEquals(WallpaperId.SPECTRUM, ConfigSanitizer.wallpaper(""))
    assertEquals(WallpaperId.SPECTRUM, ConfigSanitizer.wallpaper("removed-wallpaper"))
    assertEquals(WallpaperId.GRAPHITE, ConfigSanitizer.wallpaper("graphite"))
  }

  @Test
  fun `legacy codec preserves first valid occurrence and drops unknown duplicates and gaps`() {
    val raw = listOf(
      WidgetId.MINI_DATE.storageKey,
      "unknown",
      "",
      WidgetId.WEATHER.storageKey,
      WidgetId.MINI_DATE.storageKey,
      WidgetId.PHOTO_GALLERY.storageKey,
      WidgetId.WEATHER.storageKey,
    ).joinToString(",")

    assertEquals(
      listOf(WidgetId.MINI_DATE, WidgetId.WEATHER, WidgetId.PHOTO_GALLERY).map { it.storageKey },
      ConfigSanitizer.legacyWidgetKeys(raw),
    )
    assertEquals(emptyList<String>(), ConfigSanitizer.legacyWidgetKeys(null))
    assertEquals(emptyList<String>(), ConfigSanitizer.legacyWidgetKeys(",,unknown,"))
  }

  @Test
  fun `stored keys sanitize without imposing enum catalog order`() {
    val expected = listOf(WidgetId.PHOTO_GALLERY, WidgetId.MINI_MUSIC, WidgetId.WEATHER)
    val raw = expected.map { it.storageKey } + listOf("invalid", WidgetId.WEATHER.storageKey)

    assertEquals(expected, ConfigSanitizer.widgets(raw))
    assertEquals(expected.map { it.storageKey }, ConfigSanitizer.widgetKeys(raw))
  }

  @Test
  fun `valid layout replacement keeps order and supports empty and all widgets`() {
    val order = listOf(WidgetId.PHOTO_GALLERY, WidgetId.WEATHER, WidgetId.MINI_CLOCK)
    assertEquals(order.map { it.storageKey }, ConfigSanitizer.requireValidLayout(order))
    assertEquals(emptyList<String>(), ConfigSanitizer.requireValidLayout(emptyList()))
    assertEquals(WidgetId.entries.size, ConfigSanitizer.requireValidLayout(WidgetId.entries).size)
  }

  @Test
  fun `invalid layout replacements fail before DAO writes`() {
    assertThrows(IllegalArgumentException::class.java) {
      ConfigSanitizer.requireValidLayout(listOf(WidgetId.WEATHER, WidgetId.WEATHER))
    }
    assertThrows(IllegalArgumentException::class.java) {
      ConfigSanitizer.requireValidLayout(WidgetId.entries + WidgetId.WEATHER)
    }
    assertThrows(IllegalArgumentException::class.java) {
      ConfigSanitizer.requireValidKeys(listOf("not-a-widget"))
    }
    assertThrows(IllegalArgumentException::class.java) {
      ConfigSanitizer.requireValidKeys(listOf(WidgetId.WEATHER.storageKey, WidgetId.WEATHER.storageKey))
    }
  }

  @Test
  fun `snapshot mapping sanitizes wallpaper and widgets but retains committed revision`() {
    val snapshot = ConfigDbSnapshot(
      preferences = mapOf(ConfigKeys.SELECTED_WALLPAPER to "corrupt"),
      orderedWidgetIds = listOf(WidgetId.GROK.storageKey, "unknown", WidgetId.WEATHER.storageKey),
      layoutRevision = 42L,
      legacyMigrationVersion = 1,
    ).toDomain()

    assertEquals(WallpaperId.SPECTRUM, snapshot.wallpaperId)
    assertEquals(listOf(WidgetId.GROK, WidgetId.WEATHER), snapshot.orderedWidgetIds)
    assertEquals(42L, snapshot.layoutRevision)
  }
}
