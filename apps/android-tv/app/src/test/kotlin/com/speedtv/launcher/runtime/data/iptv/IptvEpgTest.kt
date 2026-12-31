package com.speedtv.launcher.runtime.data.iptv

import com.speedtv.launcher.ui.iptv.IptvPlaylistLoader
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import java.time.OffsetDateTime

class IptvEpgTest {
  private val xmltv = """
    <?xml version="1.0" encoding="UTF-8"?>
    <tv generator-info-name="test">
      <channel id="CCTV1综合">
        <display-name lang="zh">CCTV-1 综合</display-name>
      </channel>
      <channel id="江苏卫视">
        <display-name lang="zh">江苏卫视</display-name>
      </channel>
      <programme start="20261231190000 +0800" stop="20261231193000 +0800" channel="CCTV1综合">
        <title lang="zh">新闻联播</title>
        <desc>晚间新闻 &amp; 联播</desc>
      </programme>
      <programme start="20261231193000 +0800" stop="20261231203000 +0800" channel="CCTV1综合">
        <title lang="zh"><![CDATA[焦点访谈 <直播>]]></title>
      </programme>
      <programme start="20261231233000 +0800" stop="20270101003000 +0800" channel="江苏卫视">
        <title lang="zh">跨年晚会</title>
      </programme>
      <!-- comment with <programme start="bad"> ignored -->
      <programme start="bad" stop="20261231203000 +0800" channel="CCTV1综合">
        <title>broken time ignored</title>
      </programme>
    </tv>
  """.trimIndent()

  private fun ms(iso: String): Long = OffsetDateTime.parse(iso).toInstant().toEpochMilli()

  private fun channel(name: String, tvgId: String?, tvgName: String? = null) = IptvChannel(
    id = "id-$name",
    name = name,
    group = "央视频",
    logoUrl = null,
    streamUrl = "http://example.com/live.m3u8",
    tvgId = tvgId,
    tvgName = tvgName,
  )

  @Test
  fun `parses xmltv channels programmes and timezone offsets`() {
    val guide = XmltvParser.parse(xmltv)
    assertEquals(3, guide.totalProgrammes)
    val cctv1 = channel("CCTV1综合", "CCTV1综合")
    val programmes = guide.programmesFor(cctv1)
    assertEquals(2, programmes.size)
    assertEquals("新闻联播", programmes[0].title)
    assertEquals("晚间新闻 & 联播", programmes[0].desc)
    assertEquals(ms("2026-12-31T19:00:00+08:00"), programmes[0].startMs)
    assertEquals(ms("2026-12-31T19:30:00+08:00"), programmes[0].stopMs)
    assertEquals("焦点访谈 <直播>", programmes[1].title)
    assertNull(programmes[1].desc)
    // Broken times are ignored, comments do not create programmes.
    assertTrue(programmes.none { it.title == "broken time ignored" })
  }

  @Test
  fun `matches channels by tvg id and normalized name fallback`() {
    val guide = XmltvParser.parse(xmltv)
    val byNameVariant = channel("CCTV-1 综合", tvgId = null)
    assertEquals(2, guide.programmesFor(byNameVariant).size)
    val byTvgName = channel("anything", tvgId = "missing-id", tvgName = "江苏卫视")
    assertEquals("跨年晚会", guide.programmesFor(byTvgName).single().title)
    assertTrue(guide.programmesFor(channel("Unknown", "nope")).isEmpty())
  }

  @Test
  fun `current and next handle cross midnight programmes`() {
    val guide = XmltvParser.parse(xmltv)
    val js = channel("江苏卫视", "江苏卫视")
    assertNull(guide.current(js, ms("2026-12-31T20:00:00+08:00")))
    assertEquals("跨年晚会", guide.current(js, ms("2026-12-31T23:59:00+08:00"))?.title)
    assertEquals("跨年晚会", guide.current(js, ms("2027-01-01T00:00:00+08:00"))?.title)
    assertNull(guide.current(js, ms("2027-01-01T00:30:00+08:00")))

    val cctv = channel("CCTV1综合", "CCTV1综合")
    assertEquals("新闻联播", guide.current(cctv, ms("2026-12-31T19:15:00+08:00"))?.title)
    assertEquals("焦点访谈 <直播>", guide.next(cctv, ms("2026-12-31T19:15:00+08:00"))?.title)
    assertEquals("焦点访谈 <直播>", guide.current(cctv, ms("2026-12-31T19:30:00+08:00"))?.title)
    assertNull(guide.next(cctv, ms("2026-12-31T20:31:00+08:00")))
  }

  @Test
  fun `xmltv timestamps respect explicit offsets and reject garbage`() {
    assertEquals(ms("2026-12-31T11:30:00Z"), XmltvParser.parseXmltvTime("20261231193000 +0800"))
    assertEquals(ms("2026-12-31T19:30:00Z"), XmltvParser.parseXmltvTime("20261231193000+0000"))
    assertEquals(ms("2026-12-31T19:30:00Z"), XmltvParser.parseXmltvTime("20261231143000 -0500"))
    assertNull(XmltvParser.parseXmltvTime("20261231193000"))
    assertNull(XmltvParser.parseXmltvTime("not-a-time"))
    assertNull(XmltvParser.parseXmltvTime(null))
  }

  @Test
  fun `m3u header exposes x-tvg-url and tvg-name`() {
    val text = "\uFEFF#EXTM3U catchup=\"append\" x-tvg-url=\"http://203.0.113.10:1905/playback.xml\" catchup-source=\"x\"\n" +
      "#EXTINF:-1 tvg-id=\"CCTV1综合\" tvg-name=\"CCTV1综合\" tvg-logo=\"http://x/logo.png\" group-title=\"央视频\",CCTV1综合\n" +
      "http://203.0.113.10:1905/123\n"
    assertEquals("http://203.0.113.10:1905/playback.xml", M3uParser.parseEpgUrl(text))
    val ch = M3uParser.parse(text).single()
    assertEquals("CCTV1综合", ch.tvgId)
    assertEquals("CCTV1综合", ch.tvgName)
    assertEquals("央视频", ch.group)
    assertEquals("http://203.0.113.10:1905/123", ch.streamUrl)
    assertNull(M3uParser.parseEpgUrl("#EXTINF:-1,Name\nhttp://x/y.m3u8\n"))
  }

  @Test
  fun `server error messages are extracted from json or plain text only`() {
    assertEquals(
      "由于版权问题，该节目不可在当前地区播放",
      IptvPlaylistLoader.extractServerErrorMessage(
        """{"message":"由于版权问题，该节目不可在当前地区播放"}""",
        "application/json",
      ),
    )
    assertEquals("busy", IptvPlaylistLoader.extractServerErrorMessage("""{"error":{"message":"busy"}}""", "application/json"))
    assertEquals("msg", IptvPlaylistLoader.extractServerErrorMessage("""{"msg":"msg"}""", "application/json"))
    assertEquals(
      "节目播出调整，换个内容看看吧！",
      IptvPlaylistLoader.extractServerErrorMessage("节目播出调整，换个内容看看吧！", "text/plain"),
    )
    assertNull(IptvPlaylistLoader.extractServerErrorMessage("#EXTM3U\n#EXTINF:-1,x\nhttp://a/b.m3u8", "application/vnd.apple.mpegurl"))
    assertNull(IptvPlaylistLoader.extractServerErrorMessage("<html><body>error</body></html>", "text/html"))
    assertNull(IptvPlaylistLoader.extractServerErrorMessage("", "application/json"))
    assertNull(IptvPlaylistLoader.extractServerErrorMessage("{}", "application/json"))
  }

  @Test
  fun `hls detection covers m3u8 and extensionless server endpoints`() {
    assertTrue(IptvPlaylistLoader.isHlsStreamUrl("http://host:1905/proxy/abc.m3u8?token=1"))
    assertTrue(IptvPlaylistLoader.isHlsStreamUrl("http://host:1905/123456"))
    assertTrue(IptvPlaylistLoader.isHlsStreamUrl("http://host:1905/relay/abc"))
    assertFalse(IptvPlaylistLoader.isHlsStreamUrl("https://vd3.bdstatic.com/mda-x/720p/h264/1.mp4"))
    assertFalse(IptvPlaylistLoader.isHlsStreamUrl("http://host/live.ts"))
    assertFalse(IptvPlaylistLoader.isHlsStreamUrl("rtmp://host/live/stream"))
  }

  @Test
  fun `xmltv parser handles empty or malformed documents gracefully`() {
    val empty = XmltvParser.parse("<tv></tv>")
    assertTrue(empty.isEmpty)
    assertNotNull(XmltvParser.parse(""))
    assertNull(XmltvParser.parse("not xml at all").current(channel("X", "X"), 0L))
  }
}
