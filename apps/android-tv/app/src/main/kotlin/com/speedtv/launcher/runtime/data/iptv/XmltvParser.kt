package com.speedtv.launcher.runtime.data.iptv

import java.text.SimpleDateFormat
import java.util.Locale
import java.util.TimeZone

/** One XMLTV programme entry (times are epoch milliseconds, UTC-independent). */
data class EpgProgramme(
  val channelKey: String,
  val startMs: Long,
  val stopMs: Long,
  val title: String,
  val desc: String? = null,
) {
  fun isLiveAt(nowMs: Long): Boolean = nowMs >= startMs && nowMs < stopMs
}

/**
 * Parsed EPG index. Programmes are matched to channels by `tvg-id` first, then by normalized
 * display-name / channel name (case, whitespace and punctuation insensitive).
 */
class EpgGuide internal constructor(
  private val byChannelKey: Map<String, List<EpgProgramme>>,
  private val normalizedToKey: Map<String, String>,
) {
  val isEmpty: Boolean get() = byChannelKey.isEmpty()
  val totalProgrammes: Int get() = byChannelKey.values.sumOf { it.size }

  fun programmesFor(channel: IptvChannel): List<EpgProgramme> {
    val candidates = listOfNotNull(channel.tvgId, channel.tvgName, channel.name)
    for (candidate in candidates) {
      if (candidate.isBlank()) continue
      byChannelKey[candidate]?.let { return it }
      normalizedToKey[normalizeChannelKey(candidate)]?.let { key -> byChannelKey[key]?.let { return it } }
    }
    return emptyList()
  }

  fun current(channel: IptvChannel, nowMs: Long): EpgProgramme? =
    programmesFor(channel).firstOrNull { it.isLiveAt(nowMs) }

  fun next(channel: IptvChannel, nowMs: Long): EpgProgramme? =
    programmesFor(channel).firstOrNull { it.startMs > nowMs }

  companion object {
    val EMPTY = EpgGuide(emptyMap(), emptyMap())
  }
}

/** Case/space/punctuation-insensitive channel key used as an EPG matching fallback. */
fun normalizeChannelKey(value: String): String {
  val out = StringBuilder(value.length)
  for (ch in value.lowercase(Locale.ROOT)) {
    if (ch.isLetterOrDigit()) out.append(ch)
  }
  return out.toString()
}

/**
 * Streaming, dependency-free XMLTV parser (pure Kotlin so it runs in JVM tests and on Android
 * without DOM). Only the tags needed for a TV guide are interpreted: `<channel>`/`<display-name>`
 * and `<programme start stop channel>` with `<title>`/`<desc>`.
 */
object XmltvParser {
  private const val MAX_PROGRAMMES = 300_000

  fun parse(xml: String): EpgGuide {
    val programmes = HashMap<String, MutableList<EpgProgramme>>()
    val channelNames = HashMap<String, MutableList<String>>() // channel id -> display names
    var total = 0

    var currentChannelId: String? = null
    var pending: PendingProgramme? = null

    var i = 0
    val n = xml.length
    while (i < n) {
      val lt = xml.indexOf('<', i)
      if (lt < 0) break
      if (xml.startsWith("<!--", lt)) {
        val end = xml.indexOf("-->", lt + 4)
        i = if (end < 0) n else end + 3
        continue
      }
      if (xml.startsWith("<![CDATA[", lt)) {
        val end = xml.indexOf("]]>", lt + 9)
        i = if (end < 0) n else end + 3
        continue
      }
      val gt = findTagEnd(xml, lt + 1)
      if (gt < 0) break
      val rawTag = xml.substring(lt + 1, gt).trim()
      i = gt + 1
      if (rawTag.isEmpty() || rawTag.startsWith("?") || rawTag.startsWith("!")) continue

      if (rawTag.startsWith("/")) {
        val closing = rawTag.substring(1).trim().substringBefore(' ').lowercase(Locale.ROOT)
        when (closing) {
          "channel" -> currentChannelId = null
          "programme" -> {
            pending?.let { p ->
              if (total < MAX_PROGRAMMES && p.channelKey.isNotEmpty() && p.startMs > 0 && p.stopMs > p.startMs) {
                val title = p.title.ifBlank { "(No title)" }
                programmes.getOrPut(p.channelKey) { ArrayList() }
                  .add(EpgProgramme(p.channelKey, p.startMs, p.stopMs, title, p.desc?.takeIf { it.isNotBlank() }))
                total++
              }
            }
            pending = null
          }
        }
        continue
      }

      val selfClosing = rawTag.endsWith("/")
      val inner = rawTag.removeSuffix("/").trimEnd()
      val space = inner.indexOfFirst { it.isWhitespace() || it == '\t' || it == '\n' || it == '\r' }
      val tagName = (if (space < 0) inner else inner.substring(0, space)).lowercase(Locale.ROOT)
      val attrPart = if (space < 0) "" else inner.substring(space + 1)
      val attrs = if (attrPart.isBlank()) emptyMap() else parseAttributes(attrPart)

      when (tagName) {
        "channel" -> {
          if (!selfClosing) {
            currentChannelId = attrs["id"]?.trim()?.takeIf { it.isNotEmpty() }
          }
        }
        "display-name" -> {
          val channelId = currentChannelId
          if (channelId != null && !selfClosing) {
            val (text, nextIndex) = readElementText(xml, i, "display-name")
            i = nextIndex
            val name = decodeXmlEntities(text).trim()
            if (name.isNotEmpty()) channelNames.getOrPut(channelId) { ArrayList() }.add(name)
          }
        }
        "programme" -> {
          if (!selfClosing) {
            val channel = attrs["channel"]?.trim().orEmpty()
            val start = parseXmltvTime(attrs["start"])
            val stop = parseXmltvTime(attrs["stop"])
            pending = if (channel.isNotEmpty() && start != null && stop != null && stop > start) {
              PendingProgramme(channel, start, stop)
            } else {
              null
            }
          }
        }
        "title" -> {
          val p = pending
          if (p != null && !selfClosing) {
            val (text, nextIndex) = readElementText(xml, i, "title")
            i = nextIndex
            p.title = decodeXmlEntities(readCdataAware(text)).trim()
          }
        }
        "desc" -> {
          val p = pending
          if (p != null && !selfClosing) {
            val (text, nextIndex) = readElementText(xml, i, "desc")
            i = nextIndex
            p.desc = decodeXmlEntities(readCdataAware(text)).trim()
          }
        }
      }
    }

    val sorted = HashMap<String, List<EpgProgramme>>(programmes.size)
    for ((key, list) in programmes) {
      list.sortWith(compareBy<EpgProgramme> { it.startMs }.thenBy { it.stopMs })
      // Drop exact duplicate (start, stop, title) entries produced by overlapping feeds.
      val unique = ArrayList<EpgProgramme>(list.size)
      var lastKey: Triple<Long, Long, String>? = null
      for (p in list) {
        val keyTriple = Triple(p.startMs, p.stopMs, p.title)
        if (keyTriple != lastKey) {
          unique.add(p)
          lastKey = keyTriple
        }
      }
      sorted[key] = unique
    }

    val normalized = HashMap<String, String>()
    for ((channelId, names) in channelNames) {
      normalized.putIfAbsent(normalizeChannelKey(channelId), channelId)
      for (name in names) {
        val norm = normalizeChannelKey(name)
        if (norm.isNotEmpty()) normalized.putIfAbsent(norm, channelId)
      }
    }
    // Also allow matching a channel name to a programme channel key, not only declared channels.
    for (channelKey in sorted.keys) {
      val norm = normalizeChannelKey(channelKey)
      if (norm.isNotEmpty()) normalized.putIfAbsent(norm, channelKey)
    }
    return EpgGuide(sorted, normalized)
  }

  /**
   * Parses XMLTV timestamps like `20261231193000 +0800` (or without the space) into epoch ms,
   * honoring the explicit timezone offset rather than the device timezone.
   */
  fun parseXmltvTime(raw: String?): Long? {
    val text = raw?.trim().orEmpty()
    if (text.length < 14) return null
    val digits = text.substring(0, 14)
    if (!digits.all { it.isDigit() }) return null
    val rest = text.substring(14).trim()
    if (rest.isEmpty()) return null
    val zone = when {
      Regex("^[+-]\\d{4}$").matches(rest) -> "GMT$rest"
      Regex("^[+-]\\d{2}:\\d{2}$").matches(rest) -> "GMT${rest.replace(":", "")}"
      rest.equals("Z", ignoreCase = true) || rest.equals("UTC", ignoreCase = true) -> "UTC"
      else -> return null
    }
    val format = SimpleDateFormat("yyyyMMddHHmmss", Locale.US).apply {
      timeZone = TimeZone.getTimeZone(zone)
      isLenient = false
    }
    return runCatching { format.parse(digits)?.time }.getOrNull()
  }

  private class PendingProgramme(
    val channelKey: String,
    val startMs: Long,
    val stopMs: Long,
  ) {
    var title: String = ""
    var desc: String? = null
  }

  /** Index of the closing '>' for a tag starting at [from], ignoring '>' inside quoted values. */
  private fun findTagEnd(xml: String, from: Int): Int {
    var quote: Char? = null
    var i = from
    while (i < xml.length) {
      val c = xml[i]
      if (quote != null) {
        if (c == quote) quote = null
      } else if (c == '"' || c == '\'') {
        quote = c
      } else if (c == '>') {
        return i
      }
      i++
    }
    return -1
  }

  /** Reads text content until `</tagName` and returns (rawText, indexAfterClosingTag). */
  private fun readElementText(xml: String, start: Int, tagName: String): Pair<String, Int> {
    val close = xml.indexOf("</$tagName", start, ignoreCase = true)
    if (close < 0) return "" to xml.length
    val closeEnd = xml.indexOf('>', close)
    val raw = xml.substring(start, close)
    return raw to (if (closeEnd < 0) xml.length else closeEnd + 1)
  }

  private fun readCdataAware(raw: String): String {
    val text = raw.trim()
    if (!text.startsWith("<![CDATA[")) return text
    val end = text.indexOf("]]>")
    return if (end < 0) text.removePrefix("<![CDATA[") else text.substring(9, end)
  }

  private fun parseAttributes(input: String): Map<String, String> {
    val attrs = HashMap<String, String>()
    var i = 0
    val n = input.length
    while (i < n) {
      while (i < n && input[i].isWhitespace()) i++
      if (i >= n) break
      val keyStart = i
      while (i < n && !input[i].isWhitespace() && input[i] != '=') i++
      val key = input.substring(keyStart, i).lowercase(Locale.ROOT)
      while (i < n && input[i].isWhitespace()) i++
      if (i >= n || input[i] != '=') {
        // attribute without value; skip token
        continue
      }
      i++ // '='
      while (i < n && input[i].isWhitespace()) i++
      if (i >= n) break
      val value = StringBuilder()
      val quote = input[i]
      if (quote == '"' || quote == '\'') {
        i++
        while (i < n && input[i] != quote) {
          value.append(input[i])
          i++
        }
        if (i < n) i++ // closing quote
      } else {
        while (i < n && !input[i].isWhitespace()) {
          value.append(input[i])
          i++
        }
      }
      attrs[key] = decodeXmlEntities(value.toString())
    }
    return attrs
  }

  internal fun decodeXmlEntities(value: String): String {
    if ('&' !in value) return value
    val out = StringBuilder(value.length)
    var i = 0
    while (i < value.length) {
      val c = value[i]
      if (c != '&') {
        out.append(c)
        i++
        continue
      }
      val semi = value.indexOf(';', i + 1)
      if (semi < 0 || semi - i > 10) {
        out.append(c)
        i++
        continue
      }
      val entity = value.substring(i + 1, semi)
      val replacement: String? = when {
        entity == "amp" -> "&"
        entity == "lt" -> "<"
        entity == "gt" -> ">"
        entity == "quot" -> "\""
        entity == "apos" -> "'"
        entity.startsWith("#x") || entity.startsWith("#X") ->
          entity.substring(2).toIntOrNull(16)?.let { codePointToString(it) }
        entity.startsWith("#") ->
          entity.substring(1).toIntOrNull()?.let { codePointToString(it) }
        else -> null
      }
      if (replacement != null) {
        out.append(replacement)
        i = semi + 1
      } else {
        out.append(c)
        i++
      }
    }
    return out.toString()
  }

  private fun codePointToString(codePoint: Int): String? =
    if (Character.isValidCodePoint(codePoint) && codePoint != 0) String(Character.toChars(codePoint)) else null
}
