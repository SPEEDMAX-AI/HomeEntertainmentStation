package com.speedtv.launcher.runtime.data.iptv

/** A single playable IPTV channel parsed from an M3U playlist. */
data class IptvChannel(
  /** Stable identifier derived from tvg-id + name + stream URL (plus a suffix for duplicates). */
  val id: String,
  val name: String,
  val group: String,
  val logoUrl: String?,
  val streamUrl: String,
  val tvgId: String? = null,
  /** Playlist host this channel came from (set when one or more playlists are loaded). */
  val source: String? = null,
  /** EPG display name from `tvg-name`, used as a fallback when matching XMLTV programmes. */
  val tvgName: String? = null,
)

/**
 * Pure Kotlin (no Android / java.net) parser for IPTV playlists.
 *
 * Supported shapes:
 * ```
 * #EXTM3U
 * #EXTINF:-1 tvg-id="cctv1" tvg-name="CCTV-1" tvg-logo="http://..." group-title="News",CCTV-1 综合
 * http://host/live/user/pass/1.ts
 * ```
 * and the common Chinese TXT "genre" list:
 * ```
 * 央视频道,#genre#
 * CCTV-1,http://host/live/cctv1.m3u8
 * ```
 *
 * Rules:
 *  - Only `#EXTINF` lines open an entry; the next non-blank, non-comment line is its stream URL.
 *  - In TXT mode a line ending in `,#genre#` sets the group for the following `Name,URL` lines.
 *  - TXT entries with an unsupported / malformed URL (for example two entries glued together)
 *    are skipped instead of producing a broken channel.
 *  - `tvg-id`, `tvg-name`, `tvg-logo`, `group-title` attributes are read (quoted or bare values;
 *    commas inside quoted values do not end the attribute section).
 *  - The display name is everything after the first comma outside quotes; it may contain commas.
 *  - Display name falls back to `tvg-name`, then "Unnamed". Missing group falls back to "Ungrouped".
 *  - Stream URLs must use http, https, rtmp or rtsp and contain a host; anything else is ignored.
 *  - Other comments (`#EXTM3U`, `#EXTVLCOPT`, `#KODIPROP`, `#EXTGRP`, ...) are ignored.
 *  - Order is preserved; duplicates are kept and receive distinct ids.
 */
object M3uParser {
  const val UNGROUPED = "Ungrouped"
  const val UNNAMED = "Unnamed"
  private val SUPPORTED_SCHEMES = setOf("http", "https", "rtmp", "rtsp")
  private const val EXTINF = "#EXTINF"
  private const val GENRE_SUFFIX = "#genre#"

  /** Parses a whole playlist, returning channels in playlist order. Never throws. */
  fun parse(text: String): List<IptvChannel> {
    val channels = ArrayList<IptvChannel>()
    val usedIds = HashMap<String, Int>()
    var pending: PendingEntry? = null
    var currentGroup: String? = null
    var firstLine = true

    for (rawLine in text.lineSequence()) {
      var line = rawLine.trim()
      if (firstLine) {
        line = line.removePrefix("\uFEFF").trim()
        firstLine = false
      }
      if (line.isEmpty()) continue

      // TXT genre header, e.g. "央视频道,#genre#" (does not start with '#').
      if (line.endsWith(GENRE_SUFFIX)) {
        currentGroup = line.removeSuffix(GENRE_SUFFIX).trim().trimEnd(',').trim().takeIf { it.isNotEmpty() }
        pending = null
        continue
      }

      if (line.startsWith("#")) {
        if (isExtInfLine(line)) pending = parseExtInf(line)
        continue
      }

      val entry = pending
      if (entry != null) {
        pending = null
        if (isSupportedStreamUrl(line)) channels += buildChannel(entry, line, usedIds)
        continue
      }

      // TXT genre format: "Display name,stream URL" (group from the last #genre# header).
      val separator = line.indexOf(',')
      if (separator <= 0) continue
      val name = line.substring(0, separator).trim()
      val url = line.substring(separator + 1).trim()
      if (name.isEmpty() || !isSupportedStreamUrl(url)) continue
      val attributes = currentGroup?.let { mapOf("group-title" to it) } ?: emptyMap()
      channels += buildChannel(PendingEntry(attributes, name), url, usedIds)
    }
    return channels
  }

  /** True when [url] is an absolute http/https/rtmp/rtsp URL with a host and no whitespace. */
  fun isSupportedStreamUrl(url: String): Boolean {
    val trimmed = url.trim()
    if (trimmed.isEmpty()) return false
    if (trimmed.any { it.isWhitespace() || it.code < 0x20 }) return false
    val schemeEnd = trimmed.indexOf("://")
    if (schemeEnd <= 0) return false
    val scheme = trimmed.substring(0, schemeEnd).lowercase()
    if (scheme !in SUPPORTED_SCHEMES) return false
    val rest = trimmed.substring(schemeEnd + 3)
    val authority = rest.substringBefore('/').substringBefore('?').substringBefore('#')
    val host = authority.substringAfterLast('@').substringBefore(':')
    return host.isNotBlank()
  }

  private data class PendingEntry(
    val attributes: Map<String, String>,
    val displayName: String,
  )

  private fun isExtInfLine(line: String): Boolean {
    if (!line.startsWith(EXTINF, ignoreCase = true)) return false
    if (line.length == EXTINF.length) return true
    val next = line[EXTINF.length]
    return next == ':' || next.isWhitespace()
  }

  private fun parseExtInf(line: String): PendingEntry {
    val body = line.substring(EXTINF.length)
    val separator = findNameSeparator(body)
    val attributePart = if (separator >= 0) body.substring(0, separator) else body
    val displayName = if (separator >= 0) body.substring(separator + 1).trim() else ""
    return PendingEntry(parseAttributes(attributePart), displayName)
  }

  /** Index of the first comma that is not inside a double-quoted value, or -1. */
  private fun findNameSeparator(body: String): Int {
    var inQuotes = false
    var i = 0
    while (i < body.length) {
      val c = body[i]
      if (c == '\\' && inQuotes && i + 1 < body.length) {
        i += 2
        continue
      }
      if (c == '"') {
        if (inQuotes && i + 1 < body.length && body[i + 1] == '"') {
          i += 2
          continue
        }
        inQuotes = !inQuotes
      } else if (c == ',' && !inQuotes) {
        return i
      }
      i++
    }
    return -1
  }

  /**
   * Parses `key="value"` / `key=value` pairs. Quoted values may contain spaces, commas, `=` and
   * escaped quotes (`\"` or `""`). Tokens without `=` (for example the `:-1` duration) are skipped.
   */
  private fun parseAttributes(input: String): Map<String, String> {
    val attributes = HashMap<String, String>()
    val n = input.length
    var i = 0
    while (i < n) {
      while (i < n && (input[i].isWhitespace() || input[i] == ':' || input[i] == ',')) i++
      if (i >= n) break

      val keyStart = i
      while (i < n && !input[i].isWhitespace() && input[i] != '=' && input[i] != ':' && input[i] != ',') i++
      val key = input.substring(keyStart, i).trim()
      while (i < n && input[i].isWhitespace()) i++
      if (i >= n || input[i] != '=') continue
      i++ // consume '='
      while (i < n && input[i].isWhitespace()) i++

      val value = StringBuilder()
      if (i < n && input[i] == '"') {
        i++ // opening quote
        while (i < n) {
          val c = input[i]
          if (c == '\\' && i + 1 < n && (input[i + 1] == '"' || input[i + 1] == '\\')) {
            value.append(input[i + 1])
            i += 2
          } else if (c == '"') {
            if (i + 1 < n && input[i + 1] == '"') {
              value.append('"')
              i += 2
            } else {
              i++ // closing quote
              break
            }
          } else {
            value.append(c)
            i++
          }
        }
      } else {
        val valueStart = i
        while (i < n && !input[i].isWhitespace()) i++
        value.append(input, valueStart, i)
      }
      if (key.isNotEmpty()) attributes[key.lowercase()] = value.toString().trim()
    }
    return attributes
  }

  private fun buildChannel(
    entry: PendingEntry,
    streamUrl: String,
    usedIds: MutableMap<String, Int>,
  ): IptvChannel {
    val attrs = entry.attributes
    val tvgId = attrs["tvg-id"]?.trim()?.takeIf { it.isNotEmpty() }
    val tvgName = attrs["tvg-name"]?.trim()?.takeIf { it.isNotEmpty() }
    val name = entry.displayName.takeIf { it.isNotEmpty() } ?: tvgName ?: UNNAMED
    val group = attrs["group-title"]?.trim()?.takeIf { it.isNotEmpty() } ?: UNGROUPED
    val logoUrl = attrs["tvg-logo"]?.trim()?.takeIf { it.isNotEmpty() }

    val baseId = stableId(tvgId, name, streamUrl)
    val occurrence = (usedIds[baseId] ?: 0) + 1
    usedIds[baseId] = occurrence
    val id = if (occurrence == 1) baseId else "$baseId-$occurrence"

    return IptvChannel(
      id = id,
      name = name,
      group = group,
      logoUrl = logoUrl,
      streamUrl = streamUrl,
      tvgId = tvgId,
      tvgName = tvgName,
    )
  }

  /** Reads `x-tvg-url="..."` from the `#EXTM3U` header line, if present. */
  fun parseEpgUrl(text: String): String? {
    for (rawLine in text.lineSequence()) {
      var line = rawLine.trim()
      if (line.isEmpty()) continue
      if (line.startsWith("\uFEFF")) line = line.removePrefix("\uFEFF").trim()
      if (line.isEmpty()) continue
      if (!line.startsWith("#EXTM3U", ignoreCase = true)) return null
      val attributes = parseAttributes(line.substring("#EXTM3U".length))
      return attributes["x-tvg-url"]?.trim()?.takeIf { it.isNotEmpty() }
    }
    return null
  }

  /** 64-bit FNV-1a hash rendered as 16 lowercase hex chars. Deterministic across runs/devices. */
  internal fun stableId(tvgId: String?, name: String, streamUrl: String): String {
    val basis = "${tvgId.orEmpty()}\u0000$name\u0000$streamUrl"
    var hash = -0x340d631b7bdddcdbL // 0xcbf29ce484222325
    for (ch in basis) {
      hash = hash xor ch.code.toLong()
      hash *= 0x100000001b3L
    }
    return hash.toULong().toString(16).padStart(16, '0')
  }
}
