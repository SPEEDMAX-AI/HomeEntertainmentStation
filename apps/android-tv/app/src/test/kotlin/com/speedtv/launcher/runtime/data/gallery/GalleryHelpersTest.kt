package com.speedtv.launcher.runtime.data.gallery

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class GalleryHelpersTest {

  // --- sanitizeGalleryFileName -------------------------------------------------------------

  @Test
  fun `sanitize keeps ordinary image names untouched`() {
    assertEquals("IMG_2024-05-01.jpg", GalleryStore.sanitizeGalleryFileName("IMG_2024-05-01.jpg"))
    assertEquals("vacation.png", GalleryStore.sanitizeGalleryFileName("vacation.png"))
    assertEquals("photo", GalleryStore.sanitizeGalleryFileName("photo"))
    assertEquals("Screenshot_2024.webp", GalleryStore.sanitizeGalleryFileName("Screenshot 2024.webp"))
  }

  @Test
  fun `sanitize strips directory components from either separator style`() {
    assertEquals("cat.jpg", GalleryStore.sanitizeGalleryFileName("../../etc/passwd/cat.jpg"))
    assertEquals("cat.jpg", GalleryStore.sanitizeGalleryFileName("C:\\Users\\me\\Pictures\\cat.jpg"))
    assertEquals("evil.jpg", GalleryStore.sanitizeGalleryFileName("/evil.jpg"))
    assertEquals("photo.jpg", GalleryStore.sanitizeGalleryFileName("..\\..\\.."))
  }

  @Test
  fun `sanitize replaces unsafe and control characters with single underscores`() {
    assertEquals("my_photo_1.jpg", GalleryStore.sanitizeGalleryFileName("my<>:\"|?* photo 1.jpg"))
    assertEquals("a_b.jpg", GalleryStore.sanitizeGalleryFileName("a\n\t\r b.jpg"))
    assertEquals("a_b_c.jpg", GalleryStore.sanitizeGalleryFileName("a   ___   b   c.jpg"))
    assertEquals("holiday_2024.jpg", GalleryStore.sanitizeGalleryFileName("  holiday 2024.jpg  "))
  }

  @Test
  fun `sanitize trims leading and trailing punctuation and falls back when nothing remains`() {
    assertEquals("photo.jpg", GalleryStore.sanitizeGalleryFileName(".photo.jpg"))
    assertEquals("photo", GalleryStore.sanitizeGalleryFileName("...photo..."))
    assertEquals("photo.jpg", GalleryStore.sanitizeGalleryFileName(""))
    assertEquals("photo.jpg", GalleryStore.sanitizeGalleryFileName("   "))
    assertEquals("photo.jpg", GalleryStore.sanitizeGalleryFileName(null))
    assertEquals("photo.jpg", GalleryStore.sanitizeGalleryFileName("///"))
    assertEquals("photo.jpg", GalleryStore.sanitizeGalleryFileName("***"))
  }

  @Test
  fun `sanitize preserves unicode letters and digits`() {
    assertEquals("假期照片.jpg", GalleryStore.sanitizeGalleryFileName("假期照片.jpg"))
    assertEquals("Фото_1.png", GalleryStore.sanitizeGalleryFileName("Фото 1.png"))
  }

  @Test
  fun `sanitize truncates long names and preserves a short extension`() {
    val longJpg = "a".repeat(200) + ".jpeg"
    val sanitized = GalleryStore.sanitizeGalleryFileName(longJpg)
    assertEquals(GalleryStore.MAX_FILE_NAME_LENGTH, sanitized.length)
    assertTrue(sanitized.endsWith(".jpeg"))
    assertTrue(sanitized.startsWith("aaa"))

    val longNoExtension = "b".repeat(300)
    val truncated = GalleryStore.sanitizeGalleryFileName(longNoExtension)
    assertEquals(GalleryStore.MAX_FILE_NAME_LENGTH, truncated.length)
    assertEquals("b".repeat(GalleryStore.MAX_FILE_NAME_LENGTH), truncated)

    // A dot followed by something too long to be an extension is treated as part of the base.
    val longTail = "c".repeat(120) + "." + "d".repeat(40)
    val result = GalleryStore.sanitizeGalleryFileName(longTail)
    assertEquals(GalleryStore.MAX_FILE_NAME_LENGTH, result.length)
    assertFalse(result.contains('.'))
  }

  @Test
  fun `sanitize never returns path separators or traversal sequences`() {
    val hostile = listOf(
      "../../data/data/com.speedtv.launcher/files/gallery/x.jpg",
      "..",
      ".",
      "a/b\\c",
      "con.jpg",
      "\u0000.jpg",
    )
    for (input in hostile) {
      val sanitized = GalleryStore.sanitizeGalleryFileName(input)
      assertFalse("slash in $sanitized", sanitized.contains('/'))
      assertFalse("backslash in $sanitized", sanitized.contains('\\'))
      assertFalse("traversal in $sanitized", sanitized.contains(".."))
      assertTrue("empty for $input", sanitized.isNotEmpty())
    }
  }

  // --- uniqueGalleryFileName ---------------------------------------------------------------

  @Test
  fun `unique returns sanitized name when there is no collision`() {
    assertEquals("holiday.jpg", GalleryStore.uniqueGalleryFileName("holiday.jpg", emptySet()))
    assertEquals("holiday.jpg", GalleryStore.uniqueGalleryFileName("holiday.jpg", setOf("other.jpg", "beach.png")))
    assertEquals("photo.jpg", GalleryStore.uniqueGalleryFileName("my/photo.jpg", emptySet()))
  }

  @Test
  fun `unique appends an incrementing suffix before the extension`() {
    assertEquals("photo-1.jpg", GalleryStore.uniqueGalleryFileName("photo.jpg", setOf("photo.jpg")))
    assertEquals(
      "photo-3.jpg",
      GalleryStore.uniqueGalleryFileName("photo.jpg", setOf("photo.jpg", "photo-1.jpg", "photo-2.jpg")),
    )
    assertEquals("photo-2.jpg", GalleryStore.uniqueGalleryFileName("photo.jpg", setOf("photo-1.jpg", "photo.jpg")))
  }

  @Test
  fun `unique compares names case-insensitively`() {
    assertEquals("Photo-1.JPG", GalleryStore.uniqueGalleryFileName("Photo.JPG", setOf("photo.jpg")))
    assertEquals("PHOTO-2.PNG", GalleryStore.uniqueGalleryFileName("PHOTO.PNG", setOf("photo.png", "Photo-1.png")))
  }

  @Test
  fun `unique handles names without an extension`() {
    assertEquals("photo-1", GalleryStore.uniqueGalleryFileName("photo", setOf("photo")))
    assertEquals("photo-2", GalleryStore.uniqueGalleryFileName("photo", setOf("photo", "photo-1")))
  }

  @Test
  fun `unique fills gaps left by deletions`() {
    assertEquals("photo-2.jpg", GalleryStore.uniqueGalleryFileName("photo.jpg", setOf("photo.jpg", "photo-1.jpg", "photo-3.jpg")))
  }

  // --- computeInSampleSize -----------------------------------------------------------------

  @Test
  fun `sample size is one when the image already fits`() {
    assertEquals(1, GalleryStore.computeInSampleSize(1920, 1080, 1920))
    assertEquals(1, GalleryStore.computeInSampleSize(1080, 1920, 1920))
    assertEquals(1, GalleryStore.computeInSampleSize(800, 600, 1920))
    assertEquals(1, GalleryStore.computeInSampleSize(1, 1, 1))
  }

  @Test
  fun `sample size is the smallest power of two that brings the longest edge under the limit`() {
    assertEquals(2, GalleryStore.computeInSampleSize(1921, 1080, 1920))
    assertEquals(2, GalleryStore.computeInSampleSize(3840, 2160, 1920))
    assertEquals(4, GalleryStore.computeInSampleSize(3842, 2160, 1920))
    assertEquals(4, GalleryStore.computeInSampleSize(4032, 3024, 1920))
    assertEquals(8, GalleryStore.computeInSampleSize(8000, 6000, 1920))
    assertEquals(2, GalleryStore.computeInSampleSize(1080, 3840, 1920))
    assertEquals(2, GalleryStore.computeInSampleSize(1920, 3840, 1920))
  }

  @Test
  fun `sample size respects smaller thumbnail limits`() {
    assertEquals(4, GalleryStore.computeInSampleSize(1920, 1080, 480))
    assertEquals(16, GalleryStore.computeInSampleSize(4000, 3000, 480))
    assertEquals(1, GalleryStore.computeInSampleSize(480, 480, 480))
    assertEquals(2, GalleryStore.computeInSampleSize(481, 100, 480))
  }

  @Test
  fun `sample size is one for invalid dimensions or limits`() {
    assertEquals(1, GalleryStore.computeInSampleSize(0, 0, 1920))
    assertEquals(1, GalleryStore.computeInSampleSize(-1, 100, 1920))
    assertEquals(1, GalleryStore.computeInSampleSize(4000, 3000, 0))
    assertEquals(1, GalleryStore.computeInSampleSize(4000, 3000, -5))
  }

  @Test
  fun `downsampled longest edge never exceeds the limit`() {
    val limit = GalleryStore.MAX_DISPLAY_EDGE
    val sizes = listOf(4032 to 3024, 6000 to 4000, 12000 to 9000, 2000 to 1999, 1921 to 1, 1 to 5000)
    for ((width, height) in sizes) {
      val sample = GalleryStore.computeInSampleSize(width, height, limit)
      assertTrue("sample must be a power of two", sample > 0 && sample and (sample - 1) == 0)
      assertTrue("${width}x$height / $sample exceeds $limit", maxOf(width, height) / sample <= limit)
      if (sample > 1) {
        val half = sample / 2
        assertTrue("sample $sample is not minimal for ${width}x$height", maxOf(width, height) / half > limit)
      }
    }
  }

  // --- parseQueryString --------------------------------------------------------------------

  @Test
  fun `parse query decodes percent escapes and plus as space`() {
    assertEquals(
      mapOf("name" to "My Photo (1).jpg", "id" to "abc-123"),
      parseQueryString("name=My%20Photo%20%281%29.jpg&id=abc-123"),
    )
    assertEquals(mapOf("q" to "a b"), parseQueryString("q=a+b"))
  }

  @Test
  fun `parse query handles empty input flags and duplicates`() {
    assertEquals(emptyMap<String, String>(), parseQueryString(""))
    assertEquals(mapOf("flag" to ""), parseQueryString("flag"))
    assertEquals(mapOf("name" to "first"), parseQueryString("name=first&name=second"))
    assertEquals(mapOf("name" to ""), parseQueryString("name="))
  }

  @Test
  fun `parse query keeps malformed escapes verbatim and handles unicode`() {
    assertEquals(mapOf("name" to "100%.jpg"), parseQueryString("name=100%25.jpg"))
    assertEquals(mapOf("name" to "bad%ZZ"), parseQueryString("name=bad%ZZ"))
    assertEquals(mapOf("name" to "假期 照片.jpg"), parseQueryString("name=%E5%81%87%E6%9C%9F%20%E7%85%A7%E7%89%87.jpg"))
  }

  // --- htmlEscape / URLs / page ------------------------------------------------------------

  @Test
  fun `html escape neutralises markup and quotes`() {
    assertEquals("&lt;script&gt;alert(&#39;x&#39;)&lt;/script&gt;", htmlEscape("<script>alert('x')</script>"))
    assertEquals("a &amp; b &quot;quoted&quot;", htmlEscape("a & b \"quoted\""))
    assertEquals("plain text 123", htmlEscape("plain text 123"))
    assertEquals("", htmlEscape(""))
  }

  @Test
  fun `upload urls are formatted per address and port`() {
    assertEquals(
      listOf("http://192.168.1.20:8765", "http://10.0.0.5:8765"),
      formatUploadUrls(listOf("192.168.1.20", "10.0.0.5"), 8765),
    )
    assertEquals(emptyList<String>(), formatUploadUrls(emptyList(), 8765))
    assertEquals(listOf("http://192.168.1.20:9000"), formatUploadUrls(listOf("192.168.1.20"), 9000))
  }

  @Test
  fun `upload page is mobile friendly and targets the raw PUT upload contract`() {
    val html = GalleryUploadServer.INDEX_HTML
    assertTrue(html.contains("<title>Speed TV Gallery</title>"))
    assertTrue(html.contains("name=\"viewport\""))
    assertTrue(html.contains("type=\"file\""))
    assertTrue(html.contains("multiple"))
    assertTrue(html.contains("'PUT'"))
    assertTrue(html.contains("'/upload?name='"))
    assertTrue(html.contains("encodeURIComponent"))
    assertTrue(html.contains("xhr.send(file)"))
    assertTrue(html.contains("/api/photos"))
    assertTrue(html.contains("'DELETE'"))
    assertEquals(8765, GalleryUploadServer.DEFAULT_PORT)
    assertEquals(25L * 1024 * 1024, GalleryStore.MAX_UPLOAD_BYTES)
  }

  @Test
  fun `photo id validation only accepts lowercase storage ids`() {
    assertTrue(GalleryStore.isValidPhotoId("m1a2b3c-0123456789ab"))
    assertFalse(GalleryStore.isValidPhotoId("../secret"))
    assertFalse(GalleryStore.isValidPhotoId("UPPER"))
    assertFalse(GalleryStore.isValidPhotoId("has_underscore"))
    assertFalse(GalleryStore.isValidPhotoId(""))
    assertFalse(GalleryStore.isValidPhotoId("a".repeat(65)))
  }
}
