package com.speedtv.launcher.runtime.data.config

import com.speedtv.launcher.runtime.domain.config.LauncherConfiguration
import com.speedtv.launcher.runtime.domain.model.WallpaperId
import com.speedtv.launcher.runtime.domain.model.WidgetId

object ConfigSanitizer {
  fun wallpaper(storageKey: String?): WallpaperId = WallpaperId.entries
    .firstOrNull { it.storageKey == storageKey }
    ?: WallpaperId.SPECTRUM

  fun widgetKeys(raw: Iterable<String>?): List<String> {
    val seen = mutableSetOf<WidgetId>()
    return (raw ?: emptyList()).mapNotNull { key ->
      WidgetId.entries.firstOrNull { it.storageKey == key }?.takeIf { seen.add(it) }?.storageKey
    }
  }

  fun legacyWidgetKeys(raw: String?): List<String> = widgetKeys(raw.orEmpty().split(',').filter { it.isNotEmpty() })

  fun widgets(raw: Iterable<String>?): List<WidgetId> {
    val seen = mutableSetOf<WidgetId>()
    return (raw ?: emptyList()).mapNotNull { key ->
      WidgetId.entries.firstOrNull { it.storageKey == key }?.takeIf { seen.add(it) }
    }
  }

  fun requireValidLayout(orderedIds: List<WidgetId>): List<String> {
    require(orderedIds.size <= WidgetId.entries.size) { "Too many widgets" }
    require(orderedIds.distinct().size == orderedIds.size) { "Widget IDs must be distinct" }
    return orderedIds.map { it.storageKey }
  }

  fun requireValidKeys(orderedKeys: List<String>): List<String> {
    require(orderedKeys.size <= WidgetId.entries.size) { "Too many widgets" }
    require(orderedKeys.toSet().size == orderedKeys.size) { "Widget IDs must be distinct" }
    require(orderedKeys.all { key -> WidgetId.entries.any { it.storageKey == key } }) { "Unknown widget ID" }
    return orderedKeys
  }

  fun ConfigDbSnapshot.toDomain(): LauncherConfiguration {
    require(layoutRevision >= 0L) { "Layout revision must not be negative" }
    return LauncherConfiguration(
      wallpaperId = wallpaper(preferences[ConfigKeys.SELECTED_WALLPAPER]),
      orderedWidgetIds = widgets(orderedWidgetIds),
      layoutRevision = layoutRevision,
    )
  }
}
