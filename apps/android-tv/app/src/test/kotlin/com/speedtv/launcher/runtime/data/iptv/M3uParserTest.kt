package com.speedtv.launcher.runtime.data.iptv

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class M3uParserTest {

  @Test
  fun `typical playlist parses all attributes and keeps playlist order`() {
    val text = """
      #EXTM3U
      #EXTINF:-1 tvg-id="cctv1" tvg-name="CCTV-1" tvg-logo="http://logo.example/cctv1.png" group-title="News",CCTV-1 HD
      http://stream.example/live/user/pass/1.ts
      #EXTINF:-1 tvg-id="cctv2" tvg-name="CCTV-2" tvg-logo="http://logo.example/cctv2.png" group-title="News",CCTV-2 HD
      https://stream.example/live/user/pass/2.m3u8
      #EXTINF:-1 tvg-id="sports1" tvg-logo="" group-title="Sports",Sports One
      rtmp://stream.example/live/sports1
    """.trimIndent()

    val channels = M3uParser.parse(text)

    assertEquals(listOf("CCTV-1 HD", "CCTV-2 HD", "Sports One"), channels.map { it.name })
    assertEquals(listOf("News", "News", "Sports"), channels.map { it.group })
    assertEquals(
      listOf(
        "http://logo.example/cctv1.png",
        "http://logo.example/cctv2.png",
        null,
      ),
      channels.map { it.logoUrl },
    )
    assertEquals(listOf("cctv1", "cctv2", "sports1"), channels.map { it.tvgId })
    assertEquals(
      listOf(
        "http://stream.example/live/user/pass/1.ts",
        "https://stream.example/live/user/pass/2.m3u8",
        "rtmp://stream.example/live/sports1",
      ),
      channels.map { it.streamUrl },
    )
    assertEquals(3, channels.map { it.id }.toSet().size)
    assertTrue(channels.all { it.id.matches(Regex("[0-9a-f]{16}")) })
  }

  @Test
  fun `attributes with commas and quotes do not split the name at the wrong comma`() {
    val text = """
      #EXTM3U
      #EXTINF:-1 tvg-id="news,world" tvg-name="News \"World\"" tvg-logo="http://logo.example/a,b.png" group-title="News, World",News, World HD
      http://stream.example/news
    """.trimIndent()

    val channel = M3uParser.parse(text).single()

    assertEquals("news,world", channel.tvgId)
    assertEquals("News, World", channel.group)
    assertEquals("News, World HD", channel.name)
    assertEquals("http://logo.example/a,b.png", channel.logoUrl)
    assertEquals("http://stream.example/news", channel.streamUrl)
  }

  @Test
  fun `doubled quotes inside a quoted attribute value are unescaped`() {
    // Doubled quotes ("") are the M3U convention for a literal quote inside a quoted attribute.
    val extInf = "#EXTINF:-1 tvg-id=\"id-1\" tvg-name=\"He said \"\"Hi\"\"\" " +
      "group-title=\"Talk, \"\"Live\"\"\",Display Name"
    val text = "#EXTM3U\r\n$extInf\r\nhttp://stream.example/talk\r\n"

    val channel = M3uParser.parse(text).single()

    assertEquals("Talk, \"Live\"", channel.group)
    assertEquals("Display Name", channel.name)
  }

  @Test
  fun `missing attributes fall back to tvg-name then unnamed and ungrouped`() {
    val text = """
      #EXTM3U
      #EXTINF:-1 tvg-name="Backup Name" tvg-logo="http://logo.example/backup.png",
      http://stream.example/a
      #EXTINF:-1,Only Display
      http://stream.example/b
      #EXTINF:-1 group-title="Docs"
      http://stream.example/c
      #EXTINF:0,No Attributes
      http://stream.example/d
    """.trimIndent()

    val channels = M3uParser.parse(text)

    assertEquals(listOf("Backup Name", "Only Display", M3uParser.UNNAMED, "No Attributes"), channels.map { it.name })
    assertEquals(
      listOf(M3uParser.UNGROUPED, M3uParser.UNGROUPED, "Docs", M3uParser.UNGROUPED),
      channels.map { it.group },
    )
    assertEquals("http://logo.example/backup.png", channels[0].logoUrl)
    assertNull(channels[1].tvgId)
    assertNull(channels[1].logoUrl)
    assertNull(channels[2].logoUrl)
  }

  @Test
  fun `bare attribute values without quotes and empty group titles are handled`() {
    val text = """
      #EXTM3U
      #EXTINF:-1 tvg-id=abc123 group-title=Sports,Unquoted
      http://stream.example/unquoted
      #EXTINF:-1 tvg-id="x" group-title="" tvg-logo="   ",Blank Group
      http://stream.example/blank
    """.trimIndent()

    val channels = M3uParser.parse(text)

    assertEquals("abc123", channels[0].tvgId)
    assertEquals("Sports", channels[0].group)
    assertEquals("Unquoted", channels[0].name)
    assertEquals(M3uParser.UNGROUPED, channels[1].group)
    assertNull(channels[1].logoUrl)
  }

  @Test
  fun `CRLF line endings and a UTF-8 BOM parse identically to LF`() {
    val lines = listOf(
      "\uFEFF#EXTM3U",
      "#EXTINF:-1 tvg-id=\"a\" group-title=\"News\",Alpha",
      "http://stream.example/a",
      "",
      "#EXTINF:-1 tvg-id=\"b\" group-title=\"News\",Beta",
      "http://stream.example/b",
    )
    val lf = M3uParser.parse(lines.joinToString("\n"))
    val crlf = M3uParser.parse(lines.joinToString("\r\n") + "\r\n")
    val cr = M3uParser.parse(lines.joinToString("\r") + "\r")

    assertEquals(listOf("Alpha", "Beta"), crlf.map { it.name })
    assertEquals(lf, crlf)
    assertEquals(lf, cr)
  }

  @Test
  fun `invalid or unsupported stream URL lines are ignored`() {
    val text = """
      #EXTM3U
      #EXTINF:-1,Bad scheme ftp
      ftp://stream.example/a.ts
      #EXTINF:-1,Bad scheme file
      file:///sdcard/secret.mp4
      #EXTINF:-1,Bad scheme javascript
      javascript:alert(1)
      #EXTINF:-1,Missing host
      http://
      #EXTINF:-1,Missing scheme
      stream.example/live.ts
      #EXTINF:-1,Whitespace inside URL
      http://stream.example/live channel.ts
      #EXTINF:-1,Relative URL
      /live/channel.ts
      #EXTINF:-1,Actually valid
      https://stream.example/ok.m3u8
      #EXTINF:-1,Dangling entry without URL
    """.trimIndent()

    val channels = M3uParser.parse(text)

    assertEquals(listOf("Actually valid"), channels.map { it.name })
    assertEquals("https://stream.example/ok.m3u8", channels.single().streamUrl)
  }

  @Test
  fun `stream URL schemes are matched case-insensitively and rtsp is accepted`() {
    val text = """
      #EXTINF:-1,Upper
      HTTPS://STREAM.EXAMPLE/upper.m3u8
      #EXTINF:-1,Camera
      rtsp://user:pass@camera.example:554/live
      #EXTINF:-1,Rtmp
      RTMP://stream.example/app/key
    """.trimIndent()

    val channels = M3uParser.parse(text)

    assertEquals(listOf("Upper", "Camera", "Rtmp"), channels.map { it.name })
    assertEquals("rtsp://user:pass@camera.example:554/live", channels[1].streamUrl)
  }

  @Test
  fun `unicode and Chinese channel names and groups are preserved`() {
    val text = """
      #EXTM3U
      #EXTINF:-1 tvg-id="cctv1" tvg-name="CCTV1" group-title="央视",CCTV-1 综合
      http://stream.example/cctv1
      #EXTINF:-1 tvg-id="hunan" group-title="卫视",湖南卫视 HD
      http://stream.example/hunan
      #EXTINF:-1 group-title="香港",鳳凰衛視 Phoenix
      rtsp://stream.example/phoenix
      #EXTINF:-1 group-title="Cinéma",Chaîne Événement — 日本
      http://stream.example/unicode
    """.trimIndent()

    val channels = M3uParser.parse(text)

    assertEquals(
      listOf("CCTV-1 综合", "湖南卫视 HD", "鳳凰衛視 Phoenix", "Chaîne Événement — 日本"),
      channels.map { it.name },
    )
    assertEquals(listOf("央视", "卫视", "香港", "Cinéma"), channels.map { it.group })
    assertEquals("cctv1", channels[0].tvgId)
  }

  @Test
  fun `comments between an EXTINF line and its URL are skipped`() {
    val text = """
      #EXTM3U
      #EXTINF:-1 tvg-id="a" group-title="News",Alpha
      #EXTVLCOPT:http-user-agent=VLC
      #KODIPROP:inputstream=adaptive
      #EXTGRP:News

      http://stream.example/alpha
    """.trimIndent()

    val channels = M3uParser.parse(text)

    assertEquals(1, channels.size)
    assertEquals("Alpha", channels.single().name)
    assertEquals("http://stream.example/alpha", channels.single().streamUrl)
  }

  @Test
  fun `an EXTINF without a URL is replaced by the next EXTINF`() {
    val text = """
      #EXTM3U
      #EXTINF:-1,Discarded
      #EXTINF:-1,Kept
      http://stream.example/kept
    """.trimIndent()

    val channels = M3uParser.parse(text)

    assertEquals(listOf("Kept"), channels.map { it.name })
  }

  @Test
  fun `playlists without EXTINF entries or with only junk yield no channels`() {
    assertEquals(emptyList<IptvChannel>(), M3uParser.parse(""))
    assertEquals(emptyList<IptvChannel>(), M3uParser.parse("#EXTM3U\nhttp://stream.example/orphan\n"))
    assertEquals(emptyList<IptvChannel>(), M3uParser.parse("#EXTM3U\n\n   \n# a comment\n"))
  }

  @Test
  fun `ids are deterministic across parses and differ when the stream URL differs`() {
    val first = M3uParser.parse("#EXTINF:-1 tvg-id=\"a\" group-title=\"G\",Same Name\nhttp://stream.example/one\n").single()
    val again = M3uParser.parse("#EXTINF:-1 tvg-id=\"a\" group-title=\"G\",Same Name\nhttp://stream.example/one\n").single()
    val otherUrl = M3uParser.parse("#EXTINF:-1 tvg-id=\"a\" group-title=\"G\",Same Name\nhttp://stream.example/two\n").single()
    val otherId = M3uParser.parse("#EXTINF:-1 tvg-id=\"b\" group-title=\"G\",Same Name\nhttp://stream.example/one\n").single()

    assertEquals(first.id, again.id)
    assertNotEquals(first.id, otherUrl.id)
    assertNotEquals(first.id, otherId.id)
  }

  @Test
  fun `duplicate entries are preserved and receive distinct ids`() {
    val text = """
      #EXTM3U
      #EXTINF:-1 tvg-id="dup" group-title="News",Duplicate
      http://stream.example/dup
      #EXTINF:-1 tvg-id="dup" group-title="News",Duplicate
      http://stream.example/dup
      #EXTINF:-1 tvg-id="dup" group-title="News",Duplicate
      http://stream.example/dup
    """.trimIndent()

    val channels = M3uParser.parse(text)

    assertEquals(3, channels.size)
    assertEquals(3, channels.map { it.id }.toSet().size)
    assertEquals(listOf("Duplicate", "Duplicate", "Duplicate"), channels.map { it.name })

    // Ids for the first occurrence stay stable no matter how many duplicates follow.
    val single = M3uParser.parse("#EXTINF:-1 tvg-id=\"dup\" group-title=\"News\",Duplicate\nhttp://stream.example/dup\n").single()
    assertEquals(single.id, channels.first().id)
  }

  @Test
  fun `supported stream URL helper accepts only absolute network URLs`() {
    assertTrue(M3uParser.isSupportedStreamUrl("http://example.com/live.ts"))
    assertTrue(M3uParser.isSupportedStreamUrl("https://example.com/live.m3u8?token=abc"))
    assertTrue(M3uParser.isSupportedStreamUrl("rtmp://example.com/live/stream"))
    assertTrue(M3uParser.isSupportedStreamUrl("rtsp://192.168.1.10:554/stream1"))
    assertTrue(M3uParser.isSupportedStreamUrl("  http://example.com/trimmed  "))

    assertFalse(M3uParser.isSupportedStreamUrl(""))
    assertFalse(M3uParser.isSupportedStreamUrl("udp://239.0.0.1:1234"))
    assertFalse(M3uParser.isSupportedStreamUrl("mms://example.com/live"))
    assertFalse(M3uParser.isSupportedStreamUrl("http:///nohost"))
    assertFalse(M3uParser.isSupportedStreamUrl("http://:8080/nohost"))
    assertFalse(M3uParser.isSupportedStreamUrl("example.com/live.ts"))
    assertFalse(M3uParser.isSupportedStreamUrl("http://example.com/with space.ts"))
  }

  @Test
  fun `txt genre playlist assigns groups and skips malformed lines`() {
    val text = """
      轮播频道,#genre#
      终极拯救,https://vd3.example/720.mp4
      追龙,https://vd2.example/720.mp4
      小品,#genre#
      相亲2,https://vd3.example/a.mp4 钟点工,https://other.example/b.mp4
      小品A,http://cdn.example/x.m3u8
      无效行,不是链接
    """.trimIndent()

    val channels = M3uParser.parse(text)

    assertEquals(listOf("终极拯救", "追龙", "小品A"), channels.map { it.name })
    assertEquals(listOf("轮播频道", "轮播频道", "小品"), channels.map { it.group })
    assertEquals(
      listOf("https://vd3.example/720.mp4", "https://vd2.example/720.mp4", "http://cdn.example/x.m3u8"),
      channels.map { it.streamUrl },
    )
    assertTrue(channels.all { it.logoUrl == null && it.tvgId == null })
    assertEquals(3, channels.map { it.id }.toSet().size)
  }

  @Test
  fun `txt playlist without genre headers uses ungrouped and handles BOM and blank lines`() {
    val text = "\uFEFF\n\nCCTV5,http://example.com/cctv5.m3u8\n\nCCTV5,http://example.com/cctv5.m3u8\n"
    val channels = M3uParser.parse(text)
    assertEquals(2, channels.size)
    assertEquals(listOf(M3uParser.UNGROUPED, M3uParser.UNGROUPED), channels.map { it.group })
    assertNotEquals(channels[0].id, channels[1].id)
  }

  @Test
  fun `config splits multiple playlist links separated by spaces commas or newlines`() {
    val a = "https://live.example/tv.m3u"
    val b = "http://wangziduoqing.cn/yuan/zb.txt"
    assertEquals(listOf(a, b), IptvConfig.parsePlaylistUrls("$a $b"))
    assertEquals(listOf(a, b), IptvConfig.parsePlaylistUrls("$a,$b"))
    assertEquals(listOf(a, b), IptvConfig.parsePlaylistUrls("$a\n$b"))
    assertEquals(listOf(a, b), IptvConfig.parsePlaylistUrls("  $a , not-a-url , $b  "))
    assertTrue(IptvConfig.parsePlaylistUrls("").isEmpty())

    val config = IptvConfig(playlistUrl = "$a $b")
    assertEquals(listOf(a, b), config.effectivePlaylistUrls)
    assertEquals(a, config.effectivePlaylistUrl)
    assertTrue(config.isConfigured)
    assertFalse(IptvConfig(playlistUrl = "   ").isConfigured)
  }
}
