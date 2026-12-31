package com.speedtv.launcher.runtime.data.iptv

import android.content.Context
import android.content.SharedPreferences
import java.net.URLEncoder

/**
 * IPTV settings as stored by the launcher Settings screen.
 *
 * Storage contract (plain [SharedPreferences], NOT DataStore/SQLite):
 *  - file: "speedtv_settings"
 *  - "iptv_playlist_url": direct M3U/M3U8 playlist URL (plain support, primary path)
 *  - "iptv_xtream_server", "iptv_xtream_user", "iptv_xtream_pass": optional Xtream Codes
 *    credentials. Only used when "iptv_playlist_url" is blank; the effective playlist URL is
 *    then "<server>/get.php?username=<user>&password=<pass>&type=m3u_plus&output=ts".
 *
 * A blank/missing playlist URL without complete Xtream credentials means the IPTV source is
 * unconfigured (`effectivePlaylistUrl == null`, `isConfigured == false`).
 */
data class IptvConfig(
  val playlistUrl: String? = null,
  val xtreamServer: String? = null,
  val xtreamUser: String? = null,
  val xtreamPass: String? = null,
  /** Optional XMLTV EPG URL; when blank the M3U header `x-tvg-url` is used. */
  val epgUrl: String? = null,
) {
  /** Every playlist URL that should be fetched (supports several links separated by spaces/commas/newlines). */
  val effectivePlaylistUrls: List<String>
    get() = resolveEffectivePlaylistUrls(playlistUrl, xtreamServer, xtreamUser, xtreamPass)

  /** First playlist URL, or null when nothing is configured. */
  val effectivePlaylistUrl: String?
    get() = effectivePlaylistUrls.firstOrNull()

  val isConfigured: Boolean
    get() = effectivePlaylistUrls.isNotEmpty()

  companion object {
    const val PREFS_NAME = "speedtv_settings"
    const val KEY_PLAYLIST_URL = "iptv_playlist_url"
    const val KEY_XTREAM_SERVER = "iptv_xtream_server"
    const val KEY_XTREAM_USER = "iptv_xtream_user"
    const val KEY_XTREAM_PASS = "iptv_xtream_pass"
    const val KEY_EPG_URL = "iptv_epg_url"

    /** Reads the IPTV config from the "speedtv_settings" SharedPreferences file. */
    fun read(context: Context): IptvConfig =
      read(context.applicationContext.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE))

    /** Reads the IPTV config from an already opened prefs instance (also test-friendly). */
    fun read(prefs: SharedPreferences): IptvConfig = IptvConfig(
      playlistUrl = prefs.safeString(KEY_PLAYLIST_URL),
      xtreamServer = prefs.safeString(KEY_XTREAM_SERVER),
      xtreamUser = prefs.safeString(KEY_XTREAM_USER),
      xtreamPass = prefs.safeString(KEY_XTREAM_PASS),
      epgUrl = prefs.safeString(KEY_EPG_URL)?.trim()?.takeIf { it.isNotEmpty() },
    )

    /**
     * Resolves the effective playlist URL. A non-blank direct URL wins; otherwise complete
     * Xtream credentials produce the standard `get.php` M3U-plus URL. Returns null when
     * neither is usable.
     */
    fun resolveEffectivePlaylistUrl(
      playlistUrl: String?,
      xtreamServer: String?,
      xtreamUser: String?,
      xtreamPass: String?,
    ): String? = resolveEffectivePlaylistUrls(playlistUrl, xtreamServer, xtreamUser, xtreamPass).firstOrNull()

    /** Splits a raw playlist setting into individual http(s) URLs (spaces, commas or newlines). */
    fun parsePlaylistUrls(raw: String?): List<String> = raw
      ?.split(Regex("[\\s,]+"))
      ?.map { it.trim() }
      ?.filter { it.startsWith("http://", ignoreCase = true) || it.startsWith("https://", ignoreCase = true) }
      .orEmpty()

    fun resolveEffectivePlaylistUrls(
      playlistUrl: String?,
      xtreamServer: String?,
      xtreamUser: String?,
      xtreamPass: String?,
    ): List<String> {
      val direct = parsePlaylistUrls(playlistUrl)
      if (direct.isNotEmpty()) return direct

      val server = normalizeXtreamServer(xtreamServer) ?: return emptyList()
      val user = xtreamUser?.trim().orEmpty()
      val pass = xtreamPass?.trim().orEmpty()
      if (user.isEmpty() || pass.isEmpty()) return emptyList()
      return listOf("$server/get.php?username=${encodeQuery(user)}&password=${encodeQuery(pass)}&type=m3u_plus&output=ts")
    }

    /** Adds "http://" when the scheme is missing and drops trailing slashes. */
    fun normalizeXtreamServer(raw: String?): String? {
      val trimmed = raw?.trim().orEmpty()
      if (trimmed.isEmpty()) return null
      val withScheme = if (trimmed.contains("://")) trimmed else "http://$trimmed"
      return withScheme.trimEnd('/').takeIf { it.substringAfter("://").isNotBlank() }
    }

    private fun encodeQuery(value: String): String =
      URLEncoder.encode(value, "UTF-8").replace("+", "%20")

    private fun SharedPreferences.safeString(key: String): String? =
      runCatching { getString(key, null) }.getOrNull()
  }
}
