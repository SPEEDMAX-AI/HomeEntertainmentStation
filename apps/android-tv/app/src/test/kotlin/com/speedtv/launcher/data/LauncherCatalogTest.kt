package com.speedtv.launcher.data

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class LauncherCatalogTest {
  @Test
  fun `dock and app library preserve the web order`() {
    assertEquals(
      listOf("Netflix", "YouTube", "Prime Video", "Plex", "Disney+", "Spotify"),
      LauncherCatalog.dockApps.map { it.name },
    )
    assertEquals(
      listOf(
        "Netflix", "YouTube", "Prime Video", "Plex", "Disney+", "Spotify", "Apple TV",
        "VLC", "Jellyfin", "Steam Link", "Moonlight", "Browser", "App manager", "Preferences",
        "Play Store", "YouTube Music", "TV inputs", "Downloads", "Help & feedback",
      ),
      LauncherCatalog.libraryApps.map { it.name },
    )
    assertEquals(19, LauncherCatalog.libraryApps.size)
    assertEquals(19, LauncherCatalog.libraryApps.map { it.id }.distinct().size)
  }

  @Test
  fun `home inputs match the two local sources`() {
    assertEquals(listOf("hdmi1", "hdmi2"), LauncherCatalog.inputs.map { it.id })
    assertEquals(listOf("HDMI 1", "HDMI 2"), LauncherCatalog.inputs.map { it.name })
    assertEquals(listOf("PlayStation 5", "Live TV"), LauncherCatalog.inputs.map { it.source })
    assertEquals(listOf("Playing", "Live"), LauncherCatalog.inputs.map { it.status })
  }

  @Test
  fun `continue watching has exactly four ordered cards with fixed metadata`() {
    val media = LauncherCatalog.continueWatching
    assertEquals(listOf("dune", "last-of-us", "batman", "interstellar"), media.map { it.id })
    assertEquals(
      listOf("Dune: Part Two", "The Last of Us", "The Batman", "Interstellar"),
      media.map { it.title },
    )
    assertEquals(listOf("Max", "Max", "Max", "Prime Video"), media.map { it.source })
    assertEquals(
      listOf("2h 1m left", "S1 E6 · 18m left", "1h 12m left", "48m left"),
      media.map { it.remaining },
    )
    assertEquals(listOf(.32f, .68f, .61f, .74f), media.map { it.progress })
    assertTrue(media.all { it.progress in 0f..1f })
  }

  @Test
  fun `wallpapers include five images followed by blank`() {
    assertEquals(
      listOf(
        WallpaperId.SPECTRUM,
        WallpaperId.QUINTET,
        WallpaperId.QUARTET,
        WallpaperId.TRIAD,
        WallpaperId.DUO,
        WallpaperId.GRAPHITE,
      ),
      LauncherCatalog.wallpapers.map { it.id },
    )
    LauncherCatalog.wallpapers.dropLast(1).forEach { wallpaper ->
      assertTrue("${wallpaper.id} needs a background", wallpaper.backgroundRes != null)
      assertTrue("${wallpaper.id} needs a thumbnail", wallpaper.thumbnailRes != null)
    }
    assertNull(LauncherCatalog.wallpapers.last().backgroundRes)
    assertNull(LauncherCatalog.wallpapers.last().thumbnailRes)
  }

  @Test
  fun `all twelve widgets retain catalog order and required spans`() {
    assertEquals(WidgetId.entries.toList(), LauncherCatalog.widgets.map { it.id })
    assertEquals(12, LauncherCatalog.widgets.size)
    LauncherCatalog.widgets.filterNot { it.id == WidgetId.PHOTO_GALLERY }.forEach { definition ->
      val expectedColumns = if (definition.id.name.startsWith("MINI_")) 1 else 2
      assertEquals(definition.id.name, expectedColumns, definition.id.columnSpan)
      assertEquals(definition.id.name, 1, definition.id.rowSpan)
    }
    assertEquals(4, WidgetId.PHOTO_GALLERY.columnSpan)
    assertEquals(2, WidgetId.PHOTO_GALLERY.rowSpan)
  }
}
