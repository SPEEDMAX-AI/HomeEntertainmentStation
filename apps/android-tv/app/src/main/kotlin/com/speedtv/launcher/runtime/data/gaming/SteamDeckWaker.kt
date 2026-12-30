package com.speedtv.launcher.runtime.data.gaming

import android.content.Context
import android.content.SharedPreferences
import java.net.DatagramPacket
import java.net.DatagramSocket
import java.net.Inet4Address
import java.net.InetAddress
import java.net.InetSocketAddress
import java.net.NetworkInterface
import java.net.Socket
import java.util.Collections
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.async
import kotlinx.coroutines.awaitAll
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.withContext

/**
 * Self-contained Steam Deck helper: Wake-on-LAN magic packets, reachability probes, a bounded
 * wake-wait loop, and an optional /24 discovery scan.
 *
 * Typical parent sequence:
 *   1. [wake] the configured MAC (limited broadcast + directed subnet broadcast on UDP 9 and 7).
 *   2. [waitForOnline] the configured IP until the Deck answers ICMP or TCP 22/27036.
 *   3. Switch the TV to the configured HDMI input (handled elsewhere by TvInputManager code).
 *
 * Wake-on-LAN only works while the Deck is asleep (not powered off) and docked through Ethernet.
 * Wake over Wi-Fi is unreliable and is not attempted specially here.
 *
 * All [android.content.Context]/[SharedPreferences] usage is limited to the config helpers so the
 * pure packet, MAC, and subnet functions can run in plain JVM unit tests.
 */
object SteamDeckWaker {
  const val PREFS_NAME = "speedtv_settings"
  const val KEY_MAC = "steam_mac"
  const val KEY_IP = "steam_ip"
  const val KEY_HDMI_INPUT = "steam_hdmi_input"

  private const val MAC_LENGTH = 6
  private const val MAC_REPEAT_COUNT = 16
  private const val BROADCAST_HEADER_BYTES = 6
  private const val MAGIC_PACKET_LENGTH = BROADCAST_HEADER_BYTES + MAC_LENGTH * MAC_REPEAT_COUNT
  private val WOL_PORTS = intArrayOf(9, 7)
  private val TCP_PROBE_PORTS = intArrayOf(22, 27036)
  private const val LIMITED_BROADCAST = "255.255.255.255"
  private const val DEFAULT_PREFIX_LENGTH = 24
  private const val DISCOVERY_TCP_PORT_PRIMARY = 27036
  private const val DISCOVERY_TCP_PORT_FALLBACK = 22
  private const val DISCOVERY_BATCH_SIZE = 32
  private const val DISCOVERY_OVERALL_BUDGET_MS = 9_000L
  private const val DEFAULT_PROBE_TIMEOUT_MS = 800
  private const val TCP_27036_MAX_TIMEOUT_MS = 500
  private const val FULL_MASK = 0xFFFFFFFFL
  private val HEX_DIGITS = "0123456789ABCDEF".toCharArray()

  sealed interface WakeResult {
    data object Success : WakeResult
    data class Failure(val message: String) : WakeResult
  }

  /**
   * Raw values read from SharedPreferences "speedtv_settings". Invalid or blank values never throw;
   * they surface as `missingMac` / `missingHdmi` / null derived properties.
   */
  data class SteamDeckConfig(
    val mac: String = "",
    val ip: String = "",
    val hdmiInput: String = "",
  ) {
    /** Canonical AA:BB:CC:DD:EE:FF form, or null when [mac] is blank or malformed. */
    val macAddress: String? get() = SteamDeckWaker.parseMac(mac)?.let { SteamDeckWaker.formatMac(it) }
    val hasMac: Boolean get() = macAddress != null
    val missingMac: Boolean get() = !hasMac
    /** Trimmed IPv4 address, or null when [ip] is blank or not a valid dotted quad. */
    val ipAddress: String? get() = ip.trim().takeIf { SteamDeckWaker.isValidIpv4(it) }
    /** Trimmed HDMI input selector ("hdmi1".."hdmi4" or a TV input id), or null when unset. */
    val hdmiDestination: String? get() = hdmiInput.trim().takeIf { it.isNotEmpty() }
    val missingHdmi: Boolean get() = hdmiDestination == null
    /** True when both a valid MAC and an HDMI destination are present. */
    val isConfigured: Boolean get() = hasMac && !missingHdmi
  }

  // ---------------------------------------------------------------------------------------------
  // Pure helpers (safe for plain JVM unit tests)
  // ---------------------------------------------------------------------------------------------

  /**
   * Parses a MAC address written as `AA:BB:CC:DD:EE:FF`, `AA-BB-CC-DD-EE-FF`, or `AABBCCDDEEFF`
   * (case-insensitive, surrounding whitespace ignored). Returns 6 bytes or null when malformed.
   * Separators may not be mixed and each group must be exactly two hex digits.
   */
  fun parseMac(raw: String): ByteArray? {
    val text = raw.trim()
    if (text.isEmpty()) return null
    if (!isHex(text.first()) || !isHex(text.last())) return null
    val hasColon = text.indexOf(':') >= 0
    val hasDash = text.indexOf('-') >= 0
    val hex: String = if (hasColon || hasDash) {
      if (hasColon == hasDash) return null
      val separator = if (hasColon) ':' else '-'
      val groups = text.split(separator)
      if (groups.size != MAC_LENGTH) return null
      if (groups.any { group -> group.length != 2 || !isHex(group[0]) || !isHex(group[1]) }) return null
      buildString(MAC_LENGTH * 2) { groups.forEach { append(it) } }
    } else {
      if (text.length != MAC_LENGTH * 2) return null
      if (!text.all { isHex(it) }) return null
      text
    }
    return ByteArray(MAC_LENGTH) { index ->
      ((hexDigit(hex[index * 2]) shl 4) or hexDigit(hex[index * 2 + 1])).toByte()
    }
  }

  /** Formats 6 bytes as uppercase `AA:BB:CC:DD:EE:FF`, or null when [mac] is not 6 bytes. */
  fun formatMac(mac: ByteArray): String? {
    if (mac.size != MAC_LENGTH) return null
    return buildString(MAC_LENGTH * 3 - 1) {
      for (index in mac.indices) {
        if (index > 0) append(':')
        val value = mac[index].toInt() and 0xFF
        append(HEX_DIGITS[value ushr 4])
        append(HEX_DIGITS[value and 0x0F])
      }
    }
  }

  /**
   * Builds the 102-byte Wake-on-LAN magic packet: 6 x 0xFF followed by the MAC repeated 16 times.
   * @throws IllegalArgumentException when [mac] is not exactly 6 bytes.
   */
  fun buildMagicPacket(mac: ByteArray): ByteArray {
    require(mac.size == MAC_LENGTH) { "MAC address must be exactly $MAC_LENGTH bytes, was ${mac.size}" }
    val packet = ByteArray(MAGIC_PACKET_LENGTH)
    packet.fill(0xFF.toByte(), 0, BROADCAST_HEADER_BYTES)
    for (index in 0 until MAC_REPEAT_COUNT) {
      mac.copyInto(packet, destinationOffset = BROADCAST_HEADER_BYTES + index * MAC_LENGTH)
    }
    return packet
  }

  /** Strict dotted-quad validation: four decimal octets 0..255, no leading zeros, no whitespace inside. */
  fun isValidIpv4(raw: String): Boolean {
    val text = raw.trim()
    if (text.isEmpty()) return false
    val parts = text.split('.')
    if (parts.size != 4) return false
    return parts.all { part ->
      part.isNotEmpty() &&
        part.length <= 3 &&
        part.all { it in '0'..'9' } &&
        (part.length == 1 || part[0] != '0') &&
        part.toInt() in 0..255
    }
  }

  /**
   * Directed broadcast for [ip] under [prefixLength], e.g. 192.168.1.50/24 -> 192.168.1.255.
   * Returns null for an invalid IPv4 address or a prefix outside 0..32.
   */
  fun broadcastAddress(ip: String, prefixLength: Int = 24): String? {
    if (!isValidIpv4(ip) || prefixLength !in 0..32) return null
    val mask = maskFor(prefixLength)
    val broadcast = (ipv4ToLong(ip) and mask) or (FULL_MASK and mask.inv())
    return longToIpv4(broadcast)
  }

  /**
   * Usable host addresses for the subnet containing [ip], excluding network and broadcast
   * addresses. Supports prefixes 8..30 and returns at most [maxHosts] entries.
   */
  fun subnetHostCandidates(
    ip: String,
    prefixLength: Int = 24,
    excludeSelf: Boolean = true,
    maxHosts: Int = 254,
  ): List<String> {
    if (!isValidIpv4(ip) || prefixLength !in 8..30 || maxHosts <= 0) return emptyList()
    val mask = maskFor(prefixLength)
    val address = ipv4ToLong(ip)
    val network = address and mask
    val broadcast = network or (FULL_MASK and mask.inv())
    val firstHost = network + 1
    val lastHost = broadcast - 1
    if (lastHost < firstHost) return emptyList()
    val result = ArrayList<String>(minOf(maxHosts.toLong(), lastHost - firstHost + 1).toInt())
    var candidate = firstHost
    while (candidate <= lastHost && result.size < maxHosts) {
      if (!excludeSelf || candidate != address) result.add(longToIpv4(candidate))
      candidate++
    }
    return result
  }

  // ---------------------------------------------------------------------------------------------
  // SharedPreferences config helpers
  // ---------------------------------------------------------------------------------------------

  /** Reads steam_mac / steam_ip / steam_hdmi_input from the "speedtv_settings" preferences. */
  fun readConfig(prefs: SharedPreferences): SteamDeckConfig = SteamDeckConfig(
    mac = prefs.getString(KEY_MAC, "").orEmpty(),
    ip = prefs.getString(KEY_IP, "").orEmpty(),
    hdmiInput = prefs.getString(KEY_HDMI_INPUT, "").orEmpty(),
  )

  fun readConfig(context: Context): SteamDeckConfig = readConfig(settingsPrefs(context))

  /**
   * Persists the Gaming settings. Pass null for [ip] or [hdmiInput] to leave that key untouched;
   * pass "" to clear it. Apply is asynchronous, matching the rest of the launcher's preferences.
   */
  fun writeConfig(context: Context, mac: String, ip: String? = null, hdmiInput: String? = null) {
    val editor = settingsPrefs(context).edit().putString(KEY_MAC, mac.trim())
    if (ip != null) editor.putString(KEY_IP, ip.trim())
    if (hdmiInput != null) editor.putString(KEY_HDMI_INPUT, hdmiInput.trim())
    editor.apply()
  }

  private fun settingsPrefs(context: Context): SharedPreferences =
    context.applicationContext.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)

  // ---------------------------------------------------------------------------------------------
  // Network operations
  // ---------------------------------------------------------------------------------------------

  /**
   * Sends the Wake-on-LAN magic packet to:
   *  - 255.255.255.255 on UDP 9 and 7 (does not depend on subnet knowledge),
   *  - [subnetBroadcast] when provided and valid (e.g. [broadcastAddress] of the Deck's IP),
   *  - the local interface's /24 directed broadcast when it can be determined.
   *
   * Returns [WakeResult.Success] when at least one datagram was handed to the socket.
   * Runs on [Dispatchers.IO]; never throws for malformed MACs or socket errors.
   */
  suspend fun wake(mac: String, subnetBroadcast: String? = null): WakeResult {
    val macBytes = parseMac(mac)
      ?: return WakeResult.Failure("Invalid MAC address. Use the form AA:BB:CC:DD:EE:FF.")
    val packet = buildMagicPacket(macBytes)
    return withContext(Dispatchers.IO) {
      val targets = buildList {
        add(LIMITED_BROADCAST)
        subnetBroadcast?.trim()?.takeIf { isValidIpv4(it) }?.let { directed ->
          if (directed !in this) add(directed)
        }
        localDirectedBroadcast()?.let { directed ->
          if (directed !in this) add(directed)
        }
      }
      var sent = 0
      var lastError: Exception? = null
      try {
        val socket = DatagramSocket()
        try {
          socket.broadcast = true
          for (target in targets) {
            val address = try {
              InetAddress.getByName(target)
            } catch (error: Exception) {
              lastError = error
              null
            }
            if (address == null) continue
            for (port in WOL_PORTS) {
              try {
                socket.send(DatagramPacket(packet, packet.size, address, port))
                sent++
              } catch (error: Exception) {
                lastError = error
              }
            }
          }
        } finally {
          runCatching { socket.close() }
        }
      } catch (error: Exception) {
        return@withContext WakeResult.Failure(
          "Could not open a Wake-on-LAN socket: ${error.message ?: error.javaClass.simpleName}",
        )
      }
      if (sent > 0) {
        WakeResult.Success
      } else {
        val reason = lastError?.message ?: lastError?.javaClass?.simpleName ?: "unknown error"
        WakeResult.Failure("Could not send the Wake-on-LAN packet: $reason")
      }
    }
  }

  /**
   * Returns true when [ip] answers. Tries ICMP/TCP-echo via [InetAddress.isReachable] first, then
   * falls back to a TCP connect probe on port 22 (SSH, often disabled on SteamOS) and finally
   * port 27036 (Steam client / Remote Play). Bounded by [timeoutMs] per probe; never throws.
   */
  suspend fun isReachable(ip: String, timeoutMs: Int = DEFAULT_PROBE_TIMEOUT_MS): Boolean {
    val host = ip.trim()
    if (!isValidIpv4(host)) return false
    val timeout = timeoutMs.coerceAtLeast(50)
    return withContext(Dispatchers.IO) {
      val address = try {
        InetAddress.getByName(host)
      } catch (_: Exception) {
        return@withContext false
      }
      val icmp = try {
        address.isReachable(timeout)
      } catch (_: Exception) {
        false
      }
      if (icmp) return@withContext true
      if (probeTcp(host, TCP_PROBE_PORTS[0], timeout)) return@withContext true
      probeTcp(host, TCP_PROBE_PORTS[1], timeout.coerceAtMost(TCP_27036_MAX_TIMEOUT_MS))
    }
  }

  /**
   * Polls [isReachable] until the host answers or [timeoutMs] elapses. Returns false immediately
   * for a blank or malformed IP; callers that only know the MAC should use discovery or just
   * switch to the HDMI input after [wake].
   */
  suspend fun waitForOnline(ip: String, timeoutMs: Long = 45_000L, pollMs: Long = 2_000L): Boolean {
    if (!isValidIpv4(ip)) return false
    val host = ip.trim()
    val timeoutNanos = timeoutMs.coerceAtLeast(0L) * 1_000_000L
    val pollMillis = pollMs.coerceAtLeast(1L)
    val deadline = System.nanoTime() + timeoutNanos
    while (true) {
      if (isReachable(host)) return true
      val remainingNanos = deadline - System.nanoTime()
      if (remainingNanos <= 0L) return false
      val remainingMillis = (remainingNanos / 1_000_000L).coerceAtLeast(1L)
      delay(minOf(pollMillis, remainingMillis))
    }
  }

  /**
   * Optional discovery: scans the local /24 subnet for a host accepting TCP on port 27036 (Steam)
   * or 22 (SSH). Hosts are probed in parallel batches of 32 with [timeoutMs] (clamped to
   * 150..600 ms) per connect, under an overall ~9 second budget, so it never blocks for long.
   *
   * Limitations: assumes a /24 home LAN (the real interface prefix is not read), finds only hosts
   * with one of those ports open (an asleep Deck or a Deck with SSH off and Steam not running will
   * not answer), and may return another PC on the LAN running Steam. Treat the result as a hint to
   * confirm with the user, not as authoritative identity.
   */
  suspend fun discoverSteamDeck(timeoutMs: Int = 350): String? = withContext(Dispatchers.IO) {
    val localIp = localIpv4Address() ?: return@withContext null
    val candidates = subnetHostCandidates(
      ip = localIp,
      prefixLength = DEFAULT_PREFIX_LENGTH,
      excludeSelf = true,
      maxHosts = 254,
    )
    if (candidates.isEmpty()) return@withContext null
    val probeTimeout = timeoutMs.coerceIn(150, 600)
    val deadline = System.nanoTime() + DISCOVERY_OVERALL_BUDGET_MS * 1_000_000L
    var found: String? = null
    for (batch in candidates.chunked(DISCOVERY_BATCH_SIZE)) {
      if (System.nanoTime() >= deadline) break
      val hits = coroutineScope {
        batch.map { host ->
          async {
            if (System.nanoTime() >= deadline) {
              null
            } else if (
              probeTcp(host, DISCOVERY_TCP_PORT_PRIMARY, probeTimeout) ||
              probeTcp(host, DISCOVERY_TCP_PORT_FALLBACK, probeTimeout)
            ) {
              host
            } else {
              null
            }
          }
        }.awaitAll()
      }
      val hit = hits.firstOrNull { it != null }
      if (hit != null) {
        found = hit
        break
      }
    }
    found
  }

  // ---------------------------------------------------------------------------------------------
  // Private helpers
  // ---------------------------------------------------------------------------------------------

  private fun isHex(char: Char): Boolean = hexDigit(char) >= 0

  private fun hexDigit(char: Char): Int = when (char) {
    in '0'..'9' -> char - '0'
    in 'a'..'f' -> char - 'a' + 10
    in 'A'..'F' -> char - 'A' + 10
    else -> -1
  }

  private fun maskFor(prefixLength: Int): Long =
    if (prefixLength <= 0) 0L else (FULL_MASK shl (32 - prefixLength)) and FULL_MASK

  /** Callers must validate [ip] with [isValidIpv4] first. */
  private fun ipv4ToLong(ip: String): Long {
    var value = 0L
    for (part in ip.trim().split('.')) {
      value = (value shl 8) or (part.toLong() and 0xFF)
    }
    return value
  }

  private fun longToIpv4(value: Long): String {
    val v = value and FULL_MASK
    return "${(v ushr 24) and 0xFF}.${(v ushr 16) and 0xFF}.${(v ushr 8) and 0xFF}.${v and 0xFF}"
  }

  private fun localDirectedBroadcast(): String? {
    val localIp = localIpv4Address() ?: return null
    // Home LANs are overwhelmingly /24; the directed broadcast is only an extra target next to
    // 255.255.255.255, so guessing the prefix here is harmless.
    return broadcastAddress(localIp, DEFAULT_PREFIX_LENGTH)
  }

  /** First usable site-local IPv4 address of an active non-loopback interface, if any. */
  private fun localIpv4Address(): String? {
    return try {
      val interfaces = NetworkInterface.getNetworkInterfaces() ?: return null
      var fallback: String? = null
      for (iface in Collections.list(interfaces)) {
        if (!iface.isUp || iface.isLoopback) continue
        for (address in Collections.list(iface.inetAddresses)) {
          if (address !is Inet4Address || address.isLoopbackAddress || address.isLinkLocalAddress) continue
          val host = address.hostAddress ?: continue
          if (!isValidIpv4(host)) continue
          if (address.isSiteLocalAddress) return host
          if (fallback == null) fallback = host
        }
      }
      fallback
    } catch (_: Exception) {
      null
    }
  }

  private fun probeTcp(host: String, port: Int, timeoutMs: Int): Boolean {
    return try {
      val socket = Socket()
      try {
        socket.connect(InetSocketAddress(host, port), timeoutMs)
        true
      } finally {
        runCatching { socket.close() }
      }
    } catch (_: Exception) {
      false
    }
  }
}
