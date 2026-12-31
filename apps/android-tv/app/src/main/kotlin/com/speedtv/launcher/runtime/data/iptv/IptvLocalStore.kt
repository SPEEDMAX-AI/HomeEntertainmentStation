package com.speedtv.launcher.runtime.data.iptv

import android.content.Context
import org.json.JSONArray
import org.json.JSONObject
import java.io.File

/** Cached normalized playlist for one subscription URL set. */
data class CachedIptvPlaylist(
  val urlsKey: String,
  val fetchedAtMs: Long,
  val epgUrl: String?,
  val channels: List<IptvChannel>,
)

/**
 * Local persistence for IPTV: playlist snapshot (6-12h refresh window), XMLTV EPG body
 * (daily refresh), favourites and recently watched channel ids. Everything survives process
 * death so channel data stays available offline / on next launch.
 */
class IptvLocalStore(context: Context) {
  private val appContext = context.applicationContext
  private val prefs = appContext.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
  private val cacheDir: File = File(appContext.filesDir, CACHE_DIR)

  fun readPlaylist(urlsKey: String): CachedIptvPlaylist? = runCatching {
    val file = File(cacheDir, PLAYLIST_FILE)
    if (!file.isFile) return null
    val root = JSONObject(file.readText(Charsets.UTF_8))
    if (root.optString("urlsKey") != urlsKey) return null
    val fetchedAt = root.optLong("fetchedAtMs", 0L)
    if (fetchedAt <= 0L) return null
    val epgUrl = root.optString("epgUrl").takeIf { it.isNotBlank() && !root.isNull("epgUrl") }
    val array = root.optJSONArray("channels") ?: JSONArray()
    val channels = ArrayList<IptvChannel>(array.length())
    for (i in 0 until array.length()) {
      val o = array.optJSONObject(i) ?: continue
      val id = o.optString("id")
      val name = o.optString("name")
      val streamUrl = o.optString("streamUrl")
      if (id.isBlank() || name.isBlank() || streamUrl.isBlank()) continue
      channels += IptvChannel(
        id = id,
        name = name,
        group = o.optString("group"),
        logoUrl = o.optString("logoUrl").takeIf { it.isNotBlank() && !o.isNull("logoUrl") },
        streamUrl = streamUrl,
        tvgId = o.optString("tvgId").takeIf { it.isNotBlank() && !o.isNull("tvgId") },
        source = o.optString("source").takeIf { it.isNotBlank() && !o.isNull("source") },
        tvgName = o.optString("tvgName").takeIf { it.isNotBlank() && !o.isNull("tvgName") },
      )
    }
    if (channels.isEmpty()) return null
    CachedIptvPlaylist(urlsKey, fetchedAt, epgUrl, channels)
  }.getOrNull()

  fun writePlaylist(playlist: CachedIptvPlaylist) {
    runCatching {
      cacheDir.mkdirs()
      val array = JSONArray()
      playlist.channels.forEach { c ->
        array.put(
          JSONObject().apply {
            put("id", c.id)
            put("name", c.name)
            put("group", c.group)
            put("logoUrl", c.logoUrl ?: JSONObject.NULL)
            put("streamUrl", c.streamUrl)
            put("tvgId", c.tvgId ?: JSONObject.NULL)
            put("source", c.source ?: JSONObject.NULL)
            put("tvgName", c.tvgName ?: JSONObject.NULL)
          },
        )
      }
      val root = JSONObject().apply {
        put("urlsKey", playlist.urlsKey)
        put("fetchedAtMs", playlist.fetchedAtMs)
        put("epgUrl", playlist.epgUrl ?: JSONObject.NULL)
        put("channels", array)
      }
      val tmp = File(cacheDir, "$PLAYLIST_FILE.tmp")
      tmp.writeText(root.toString(), Charsets.UTF_8)
      val target = File(cacheDir, PLAYLIST_FILE)
      if (!tmp.renameTo(target)) {
        target.delete()
        tmp.renameTo(target)
      }
    }
  }

  /** Cached raw XMLTV body + fetch time for [epgUrl], or null when missing/for another URL. */
  fun readEpg(epgUrl: String): Pair<String, Long>? = runCatching {
    if (prefs.getString(KEY_EPG_URL, null) != epgUrl) return null
    val fetchedAt = prefs.getLong(KEY_EPG_FETCHED_AT, 0L)
    if (fetchedAt <= 0L) return null
    val file = File(cacheDir, EPG_FILE)
    if (!file.isFile || file.length() <= 0L) return null
    file.readText(Charsets.UTF_8) to fetchedAt
  }.getOrNull()

  fun writeEpg(epgUrl: String, xml: String, fetchedAtMs: Long) {
    runCatching {
      cacheDir.mkdirs()
      val tmp = File(cacheDir, "$EPG_FILE.tmp")
      tmp.writeText(xml, Charsets.UTF_8)
      val target = File(cacheDir, EPG_FILE)
      if (!tmp.renameTo(target)) {
        target.delete()
        tmp.renameTo(target)
      }
      prefs.edit().putString(KEY_EPG_URL, epgUrl).putLong(KEY_EPG_FETCHED_AT, fetchedAtMs).apply()
    }
  }

  fun loadFavourites(): List<String> =
    prefs.getStringSet(KEY_FAVOURITES, emptySet()).orEmpty().toList().sorted()

  fun saveFavourites(ids: Collection<String>) {
    prefs.edit().putStringSet(KEY_FAVOURITES, ids.toSet()).apply()
  }

  fun loadRecents(): List<String> = runCatching {
    val raw = prefs.getString(KEY_RECENTS, null) ?: return emptyList()
    val array = JSONArray(raw)
    (0 until array.length()).mapNotNull { array.optString(it).takeIf { id -> id.isNotBlank() } }
  }.getOrDefault(emptyList())

  fun saveRecents(ids: List<String>) {
    runCatching {
      prefs.edit().putString(KEY_RECENTS, JSONArray(ids).toString()).apply()
    }
  }

  companion object {
    const val PREFS_NAME = "speedtv_iptv_local"
    const val CACHE_DIR = "iptv_cache"
    const val PLAYLIST_FILE = "playlist.json"
    const val EPG_FILE = "epg.xml"
    private const val KEY_EPG_URL = "epg_url"
    private const val KEY_EPG_FETCHED_AT = "epg_fetched_at"
    private const val KEY_FAVOURITES = "favourites"
    private const val KEY_RECENTS = "recents"
    const val PLAYLIST_TTL_MS = 6L * 60L * 60L * 1000L
    const val EPG_TTL_MS = 12L * 60L * 60L * 1000L
    const val MAX_RECENTS = 30
  }
}
