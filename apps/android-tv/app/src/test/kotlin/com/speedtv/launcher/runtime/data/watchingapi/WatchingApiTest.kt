package com.speedtv.launcher.runtime.data.watchingapi

import com.speedtv.launcher.runtime.domain.model.MediaItem
import com.speedtv.launcher.runtime.domain.model.MediaKind
import com.speedtv.launcher.runtime.domain.model.WatchNextType
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.BufferedInputStream
import java.net.HttpURLConnection
import java.net.URL
import java.util.concurrent.atomic.AtomicReference

class WatchingApiTest {
  private fun continueItem(
    n: Int,
    packageName: String = "com.netflix.ninja",
    title: String = "Movie $n",
    internalId: String = "nf-$n",
  ) = MediaItem(
    id = "tvprovider:$packageName:$n",
    title = title,
    source = packageName,
    remaining = "44m left",
    detail = "Episode $n description",
    artworkRes = 0,
    progress = 0.5f,
    sourceColorArgb = 0,
    sourceProviderId = "tvprovider-watch-next",
    sourcePackageName = packageName,
    artworkUri = "https://image.example/poster-$n.jpg",
    thumbnailUri = "https://image.example/thumb-$n.jpg",
    playbackIntentUri = "https://www.netflix.com/watch/$n",
    kind = MediaKind.CONTINUE_WATCHING,
    watchNextType = if (n == 1) WatchNextType.NEW else WatchNextType.CONTINUE,
    lastEngagementTimeMs = 1_798_000_000_000L + n * 1000L,
    durationMs = 6_200_000L + n,
    playbackPositionMs = 3_120_000L,
    internalProviderId = internalId,
    contentType = "movie",
  )

  private fun recommendedItem(n: Int) = MediaItem(
    id = "tvprovider-preview:com.haystack.android:$n",
    title = "News clip $n",
    source = "Haystack News",
    remaining = "",
    detail = "Breaking news description $n",
    artworkRes = 0,
    progress = 0f,
    sourceColorArgb = 0,
    sourceProviderId = "tvprovider-preview",
    sourcePackageName = "com.haystack.android",
    artworkUri = "https://image.example/news-$n.png",
    previewVideoUri = "https://stream.example/secret-$n.m3u8",
    playbackIntentUri = null,
    kind = MediaKind.RECOMMENDATION,
    internalProviderId = "hs-$n",
    contentType = "video",
    contentId = "content-$n",
  )

  private fun snapshot(cw: Int = 3, rec: Int = 25, ready: Boolean = true) = WatchingApiSnapshot(
    ready = ready,
    continueWatching = (1..cw).map { continueItem(it) },
    recommendations = (1..rec).map { recommendedItem(it) },
  )

  @Test
  fun `health json matches the api contract`() {
    val json = watchingHealthJson("1.0", 1_798_700_000_000L)
    assertTrue(json.contains("\"ok\":true"))
    assertTrue(json.contains("\"service\":\"relay-tv-watching\""))
    assertTrue(json.contains("\"version\":1"))
    assertTrue(json.contains("\"launcherVersion\":\"1.0\""))
    assertTrue(Regex("\"serverTime\":\"\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2}Z\"").containsMatchIn(json))
  }

  @Test
  fun `limit parsing defaults clamps and rejects invalid values`() {
    assertEquals(20, parseWatchingLimit(null))
    assertEquals(20, parseWatchingLimit(""))
    assertEquals(5, parseWatchingLimit("5"))
    assertEquals(50, parseWatchingLimit("50"))
    assertEquals(50, parseWatchingLimit("999"))
    listOf("0", "-3", "abc", "2.5").forEach { raw ->
      val error = runCatching { parseWatchingLimit(raw) }.exceptionOrNull()
      assertTrue("expected invalid limit for $raw", error is WatchingQueryException)
      assertEquals("INVALID_LIMIT", (error as WatchingQueryException).code)
    }
  }

  @Test
  fun `cursor matches documented base64 format and round trips`() {
    assertEquals("eyJvZmZzZXQiOjIwfQ==", encodeWatchingCursor(20))
    assertEquals(20, decodeWatchingCursor("eyJvZmZzZXQiOjIwfQ=="))
    assertEquals(0, decodeWatchingCursor(null))
    assertEquals(0, decodeWatchingCursor(""))
    assertEquals(40, decodeWatchingCursor(encodeWatchingCursor(40)))
    listOf("not-base64!!", "aGVsbG8=", "eyJvZmZzZXQiOi0x fQ==").forEach { raw ->
      val error = runCatching { decodeWatchingCursor(raw) }.exceptionOrNull()
      assertTrue(error is WatchingQueryException)
      assertEquals("INVALID_CURSOR", (error as WatchingQueryException).code)
    }
  }

  @Test
  fun `watching payload has sections order totals and continue item fields`() {
    val payload = buildWatchingPayload(snapshot(), limit = 20, cursor = null, nowMs = 1_798_700_000_000L)
    val json = payload.json
    assertTrue(json.contains("\"schemaVersion\":1"))
    assertTrue(json.contains("\"revision\":\"${payload.revision}\""))
    val cwIndex = json.indexOf("\"id\":\"continue-watching\",\"title\":\"Continue watching\"")
    val recIndex = json.indexOf("\"id\":\"recommended\",\"title\":\"Recommended\"")
    assertTrue(cwIndex > 0 && recIndex > cwIndex)
    assertTrue(json.contains("\"total\":3,\"items\":["))
    assertTrue(json.contains("\"total\":25"))

    // Continue watching required fields.
    val cwItem = extractFirstItem(json.substring(cwIndex, recIndex))
    assertNotNull(cwItem)
    assertTrue(cwItem!!.contains("\"id\":\"netflix:movie:nf-1\""))
    assertTrue(cwItem.contains("\"title\":\"Movie 1\""))
    assertTrue(cwItem.contains("\"subtitle\":\"Netflix · 44m left\""))
    assertTrue(cwItem.contains("\"provider\":\"Netflix\""))
    assertTrue(cwItem.contains("\"contentType\":\"movie\""))
    assertTrue(cwItem.contains("\"positionMs\":3120000,\"durationMs\":6200001,\"percent\":50.3"))
    assertTrue(cwItem.contains("\"lastWatchedAt\":\"2026-12-"))
    assertTrue(cwItem.contains("\"badges\":[\"NEW\"]"))
    assertTrue(cwItem.contains("\"kind\":\"deeplink\""))
    assertTrue(cwItem.contains("\"uri\":\"https://www.netflix.com/watch/1\""))
    assertTrue(cwItem.contains("\"package\":\"com.netflix.ninja\""))
    // Artwork: asset URLs for thumbnail + backdrop, poster always present as null.
    val assetBase = "http://127.0.0.1:8787/v1/assets/"
    assertTrue(cwItem.contains("\"thumbnail\":\"$assetBase${assetKeyForUri("https://image.example/thumb-1.jpg")}\""))
    assertTrue(cwItem.contains("\"backdrop\":\"$assetBase${assetKeyForUri("https://image.example/poster-1.jpg")}\""))
    assertTrue(cwItem.contains("\"poster\":null"))
    // No raw preview video stream / secret URLs leak into the payload.
    assertFalse(json.contains("stream.example"))
    assertFalse(json.contains("secret-"))
  }

  @Test
  fun `recommended pagination returns every item once with working cursors`() {
    val snap = snapshot(cw = 2, rec = 45)
    val first = buildWatchingPayload(snap, limit = 20, cursor = null, nowMs = 1000L)
    val firstJson = first.json
    val nextCursor = Regex("\"nextCursor\":\"([^\"]+)\"").find(firstJson)?.groupValues?.get(1)
    assertNotNull(nextCursor)
    val ids1 = idsInSection(firstJson, "recommended")
    assertEquals(20, ids1.size)
    assertEquals(ids1.size, ids1.toSet().size)
    assertTrue(ids1.first() == "haystack:video:hs-1")

    val second = buildWatchingPayload(snap, limit = 20, cursor = nextCursor, nowMs = 2000L)
    val ids2 = idsInSection(second.json, "recommended")
    assertEquals(20, ids2.size)
    val next2 = Regex("\"nextCursor\":\"([^\"]+)\"").find(second.json)?.groupValues?.get(1)
    assertNotNull(next2)

    val third = buildWatchingPayload(snap, limit = 20, cursor = next2, nowMs = 3000L)
    val ids3 = idsInSection(third.json, "recommended")
    assertEquals(5, ids3.size)
    assertFalse(third.json.contains("nextCursor"))

    val all = ids1 + ids2 + ids3
    assertEquals(45, all.size)
    assertEquals(45, all.toSet().size)
    assertEquals(all, (1..45).map { "haystack:video:hs-$it" })
    // Revision stays stable across pages/time as long as content is unchanged.
    assertEquals(first.revision, second.revision)
    assertEquals(first.revision, third.revision)
    // Continue watching ignores the cursor and stays on its first page.
    assertEquals(idsInSection(firstJson, "continue-watching"), idsInSection(second.json, "continue-watching"))
  }

  @Test
  fun `recommended items carry null progress and app launch fallback`() {
    val payload = buildWatchingPayload(snapshot(cw = 1, rec = 1), limit = 20, cursor = null, nowMs = 1000L)
    val recPart = payload.json.substring(payload.json.indexOf("\"id\":\"recommended\""))
    val item = extractFirstItem(recPart)!!
    assertTrue(item.contains("\"progress\":null"))
    assertTrue(item.contains("\"kind\":\"app\""))
    assertTrue(item.contains("\"uri\":\"\""))
    assertTrue(item.contains("\"package\":\"com.haystack.android\""))
    assertTrue(item.contains("\"contentType\":\"video\""))
    assertFalse(item.contains("lastWatchedAt"))
    assertTrue(item.contains("\"badges\":[]"))
    assertTrue(item.contains("\"subtitle\":\"Breaking news description 1\""))
    // thumbnail falls back to artworkUri (png extension preserved)
    assertTrue(item.contains("/v1/assets/${assetKeyForUri("https://image.example/news-1.png")}"))
  }

  @Test
  fun `intent uri launch is classified as intent and missing artwork yields nulls`() {
    val item = continueItem(7).copy(
      // Extended Android Intent URI (provider deeplink + #Intent;...;end) must also be "intent".
      playbackIntentUri = "https://www.netflix.com/deeplink?x=1#Intent;package=com.netflix.ninja;end",
      artworkUri = null,
      thumbnailUri = null,
    )
    val snap = WatchingApiSnapshot(ready = true, continueWatching = listOf(item), recommendations = emptyList())
    val json = buildWatchingPayload(snap, 20, null, 5000L).json
    val itemJson = extractFirstItem(json)!!
    assertTrue(itemJson.contains("\"kind\":\"intent\""))
    assertTrue(itemJson.contains("\"thumbnail\":null"))
    assertTrue(itemJson.contains("\"backdrop\":null"))
    assertTrue(itemJson.contains("\"poster\":null"))
  }

  @Test
  fun `an intent uri launch reports the app the intent names not the publisher`() {
    // TvProvider stamps every row with its publishing package, so a row can only point at another
    // app through its intent URI. The hub's open_intent (and its app-only fallback) has to name
    // that app, otherwise it opens the publisher instead of reporting the missing app.
    val item = recommendedItem(9).copy(
      sourcePackageName = "com.speedtv.qa.mediafixture",
      playbackIntentUri = "intent:#Intent;action=com.netflix.ninja.action.PLAY;package=com.netflix.ninja;end",
    )
    val snap = WatchingApiSnapshot(ready = true, continueWatching = emptyList(), recommendations = listOf(item))
    val json = buildWatchingPayload(snap, 20, null, 5000L).json
    val itemJson = extractFirstItem(json.substring(json.indexOf("\"id\":\"recommended\"")))!!
    assertTrue(itemJson.contains("\"kind\":\"intent\""))
    assertTrue(itemJson.contains("\"package\":\"com.netflix.ninja\""))
    assertFalse(itemJson.contains("\"package\":\"com.speedtv.qa.mediafixture\""))
  }

  @Test
  fun `launch package falls back to the publisher when the intent names none`() {
    val componentOnly = recommendedItem(3).copy(
      sourcePackageName = "com.speedtv.qa.mediafixture",
      playbackIntentUri = "intent:#Intent;action=com.speedtv.qa.mediafixture.PLAY;component=" +
        "com.speedtv.qa.mediafixture/.FixtureActivity;end",
    )
    val webDeeplink = recommendedItem(4).copy(
      sourcePackageName = "com.haystack.android",
      // A `package=` query parameter on a web link is not an intent package.
      playbackIntentUri = "https://news.example/watch?package=evil.example&id=4",
    )
    val snap = WatchingApiSnapshot(
      ready = true,
      continueWatching = emptyList(),
      recommendations = listOf(componentOnly, webDeeplink),
    )
    val json = buildWatchingPayload(snap, 20, null, 5000L).json
    assertEquals(2, idsInSection(json, "recommended").size)
    assertTrue(json.contains("\"package\":\"com.speedtv.qa.mediafixture\""))
    assertTrue(json.contains("\"package\":\"com.haystack.android\""))
    assertFalse(json.contains("\"package\":\"evil.example\""))
  }

  @Test
  fun `same media across sections shares the same stable content id`() {
    val shared = recommendedItem(9).copy(
      internalProviderId = "shared-9",
      contentId = null,
      sourcePackageName = "com.netflix.ninja",
      contentType = "series",
    )
    val first = contentIdFor(shared)
    val second = contentIdFor(shared.copy(id = "different-row-id", title = "Changed title"))
    assertEquals(first, second)
    assertEquals("netflix:series:shared-9", first)
    assertEquals("netflix:series:shared-9", contentIdFor(shared.copy(internalProviderId = "shared-9")))
  }

  @Test
  fun `revision changes when content changes and stays stable otherwise`() {
    val snap = snapshot(cw = 2, rec = 3)
    val a = watchingRevision(snap)
    val b = watchingRevision(snapshot(cw = 2, rec = 3))
    assertEquals(a, b)
    assertTrue(a.matches(Regex("[0-9a-f]{16}")))
    val changed = snap.copy(continueWatching = listOf(continueItem(1).copy(playbackPositionMs = 5_000_000L), continueItem(2)))
    assertFalse(a == watchingRevision(changed))
    val added = snap.copy(recommendations = snap.recommendations + recommendedItem(99))
    assertFalse(a == watchingRevision(added))
  }

  @Test
  fun `asset keys are traversal safe and stable`() {
    val key = assetKeyForUri("https://image.example/a/b/poster.jpg?token=123")
    assertTrue(WatchingApi.ASSET_KEY_REGEX.matches(key))
    assertEquals(key, assetKeyForUri("https://image.example/a/b/poster.jpg?token=123"))
    assertTrue(key.endsWith(".jpg"))
    assertTrue(assetKeyForUri("https://x/y.png").endsWith(".png"))
    assertTrue(assetKeyForUri("https://x/y.webp").endsWith(".webp"))
    assertFalse(WatchingApi.ASSET_KEY_REGEX.matches("../secret.jpg"))
    assertFalse(WatchingApi.ASSET_KEY_REGEX.matches("abc/def.jpg"))
    assertNull(assetUrlFor("file:///data/secret.jpg"))
    assertNull(assetUrlFor("android.resource://pkg/123"))
    assertEquals(
      "http://127.0.0.1:8787/v1/assets/$key",
      assetUrlFor("https://image.example/a/b/poster.jpg?token=123"),
    )
  }

  @Test
  fun `provider labels map known packages and preserve human channel names`() {
    assertEquals("Netflix", WatchingApi.defaultProviderLabel(continueItem(1)))
    assertEquals(
      "Prime Video",
      WatchingApi.defaultProviderLabel(continueItem(1, packageName = "com.amazon.amazonvideo.livingroom")),
    )
    assertEquals("Haystack News", WatchingApi.defaultProviderLabel(recommendedItem(1)))
    assertEquals(
      "My Channel",
      WatchingApi.defaultProviderLabel(continueItem(1, packageName = "com.unknown.tv").copy(source = "My Channel")),
    )
  }

  // ---------------------------------------------------------------------------------------------
  // Local HTTP server integration tests (loopback, ephemeral port).
  // ---------------------------------------------------------------------------------------------

  private fun httpGet(
    port: Int,
    path: String,
    headers: Map<String, String> = emptyMap(),
  ): Triple<Int, Map<String, String>, ByteArray> = httpRequest("GET", port, path, null, headers)

  private fun httpPost(
    port: Int,
    path: String,
    body: String,
    headers: Map<String, String> = emptyMap(),
  ): Triple<Int, Map<String, String>, ByteArray> = httpRequest("POST", port, path, body, headers)

  private fun httpRequest(
    method: String,
    port: Int,
    path: String,
    body: String?,
    headers: Map<String, String>,
  ): Triple<Int, Map<String, String>, ByteArray> {
    val connection = URL("http://127.0.0.1:$port$path").openConnection() as HttpURLConnection
    try {
      connection.requestMethod = method
      connection.connectTimeout = 3000
      connection.readTimeout = 3000
      connection.instanceFollowRedirects = false
      headers.forEach { (k, v) -> connection.setRequestProperty(k, v) }
      if (body != null) {
        connection.doOutput = true
        connection.setRequestProperty("Content-Type", "application/json; charset=utf-8")
        connection.outputStream.use { it.write(body.toByteArray(Charsets.UTF_8)) }
      }
      val status = connection.responseCode
      val stream = if (status in 200..299) connection.inputStream else connection.errorStream
      val body = stream?.use { input ->
        val out = java.io.ByteArrayOutputStream()
        input.copyTo(out)
        out.toByteArray()
      } ?: ByteArray(0)
      val responseHeaders = connection.headerFields
        .filterKeys { it != null }
        .mapKeys { it.key.lowercase() }
        .mapValues { it.value.joinToString(",") }
      return Triple(status, responseHeaders, body)
    } finally {
      connection.disconnect()
    }
  }

  private fun pngBytes(): ByteArray = byteArrayOf(
    0x89.toByte(), 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 0,
  )

  @Test
  fun `server serves health watching etag assets and error responses`() {
    val snapshotRef = AtomicReference(WatchingApiSnapshot(ready = false))
    val png = pngBytes()
    val resolver = WatchingAssetResolver { path ->
      if (path.endsWith(".png")) WatchingAsset(png, "image/png") else null
    }
    val server = WatchingApiServer(
      snapshotProvider = { snapshotRef.get() },
      assetResolver = resolver,
      launcherVersion = "1.0",
      port = 0,
      nowMs = { 1_798_700_000_000L },
    )
    assertTrue(server.start())
    val port = server.boundPort!!
    try {
      // Health is available even before Watching data is ready.
      val (healthStatus, healthHeaders, healthBody) = httpGet(port, "/v1/health")
      assertEquals(200, healthStatus)
      assertTrue(healthHeaders["content-type"]!!.startsWith("application/json"))
      val health = String(healthBody, Charsets.UTF_8)
      assertTrue(health.contains("\"ok\":true"))
      assertTrue(health.contains("\"service\":\"relay-tv-watching\""))

      // Watching before data loads → 503 JSON error, never an empty success.
      val (notReadyStatus, notReadyHeaders, notReadyBody) = httpGet(port, "/v1/watching?limit=20")
      assertEquals(503, notReadyStatus)
      assertTrue(notReadyHeaders["content-type"]!!.contains("application/json; charset=utf-8"))
      val notReady = String(notReadyBody, Charsets.UTF_8)
      assertTrue(notReady.contains("\"code\":\"WATCHING_UNAVAILABLE\""))

      snapshotRef.set(snapshot(cw = 2, rec = 22, ready = true))
      val (okStatus, okHeaders, okBody) = httpGet(port, "/v1/watching?limit=20")
      assertEquals(200, okStatus)
      assertEquals("application/json; charset=utf-8", okHeaders["content-type"])
      val json = String(okBody, Charsets.UTF_8)
      assertTrue(json.contains("\"schemaVersion\":1"))
      assertTrue(json.contains("\"id\":\"continue-watching\""))
      assertTrue(json.contains("\"id\":\"recommended\""))
      assertTrue(json.contains("\"total\":22"))
      assertNotNull(Regex("\"nextCursor\":\"([^\"]+)\"").find(json))
      val etag = okHeaders["etag"]
      assertNotNull(etag)

      // ETag / If-None-Match → 304 without body.
      // Cursor pagination over HTTP (regression: Android ICU rejected the cursor regex with 500).
      val firstPageCursor = Regex("\"nextCursor\":\"([^\"]+)\"").find(json)!!.groupValues[1]
      val encodedCursor = java.net.URLEncoder.encode(firstPageCursor, "UTF-8")
      val (page2Status, _, page2Body) = httpGet(port, "/v1/watching?limit=20&cursor=$encodedCursor")
      assertEquals(200, page2Status)
      val page2Json = String(page2Body, Charsets.UTF_8)
      assertFalse(page2Json.contains("\"nextCursor\""))
      val page2Recommended = idsInSection(page2Json, "recommended")
      assertEquals(listOf("haystack:video:hs-21", "haystack:video:hs-22"), page2Recommended)
      // Continue watching ignores the cursor and stays on its first page.
      assertEquals(idsInSection(json, "continue-watching"), idsInSection(page2Json, "continue-watching"))

      val (notModified, _, notModifiedBody) = httpGet(port, "/v1/watching?limit=20", mapOf("If-None-Match" to etag!!))
      assertEquals(304, notModified)
      assertEquals(0, notModifiedBody.size)

      // Invalid limit / cursor → 400 JSON.
      val (badLimit, _, badLimitBody) = httpGet(port, "/v1/watching?limit=abc")
      assertEquals(400, badLimit)
      assertTrue(String(badLimitBody).contains("INVALID_LIMIT"))
      val (badCursor, _, badCursorBody) = httpGet(port, "/v1/watching?cursor=%%%")
      assertEquals(400, badCursor)
      assertTrue(String(badCursorBody).contains("INVALID_CURSOR"))

      // Asset route serves images with image content type.
      val (assetStatus, assetHeaders, assetBody) = httpGet(port, "/v1/assets/0123456789abcdef01234567.png")
      assertEquals(200, assetStatus)
      assertEquals("image/png", assetHeaders["content-type"])
      assertTrue(assetBody.contentEquals(png))
      // Missing asset / traversal attempts → 404 JSON.
      val (missingAsset, _, missingBody) = httpGet(port, "/v1/assets/0123456789abcdef01234567.jpg")
      assertEquals(404, missingAsset)
      assertTrue(String(missingBody).contains("ASSET_NOT_FOUND"))
      val (traversal, _, traversalBody) = httpGet(port, "/v1/assets/..%2F..%2Fsecret.jpg")
      assertEquals(404, traversal)
      assertTrue(String(traversalBody).contains("\"error\""))

      // Unknown path → 404 JSON.
      val (unknown, _, unknownBody) = httpGet(port, "/nope")
      assertEquals(404, unknown)
      assertTrue(String(unknownBody).contains("\"code\":\"NOT_FOUND\""))
    } finally {
      server.stop()
    }
    // After stop, connection is refused (health fails).
    val refused = runCatching { httpGet(port, "/v1/health") }.exceptionOrNull()
    assertNotNull(refused)
  }

  @Test
  fun `asset base url follows the request host header`() {
    // The desktop client reaches the server through an adb forward, so the payload must use
    // the Host it connected to (e.g. 8788 for an emulator), not the listen port.
    assertEquals("http://127.0.0.1:8788", assetBaseUrlFor("127.0.0.1:8788"))
    assertEquals("http://192.168.1.88:8787", assetBaseUrlFor(" 192.168.1.88:8787 "))
    // Missing or malformed Host falls back to the device listen address.
    assertEquals("http://127.0.0.1:8787", assetBaseUrlFor(null))
    assertEquals("http://127.0.0.1:8787", assetBaseUrlFor(""))
    assertEquals("http://127.0.0.1:8787", assetBaseUrlFor("evil/host"))
    assertEquals("http://127.0.0.1:8787", assetBaseUrlFor("user@host"))
    assertEquals("http://127.0.0.1:8787", assetBaseUrlFor("bad host"))
    assertEquals("http://127.0.0.1:9000", assetBaseUrlFor(null, 9000))
  }

  @Test
  fun `d1 execute needs the device token and runs open_intent steps only`() {
    val seen = java.util.concurrent.atomic.AtomicReference<D1OpenIntent?>(null)
    val executor = D1StepExecutor { request ->
      seen.set(request)
      if (request.packageName == "com.missing.app") {
        D1ExecuteResult.failed(D1ErrorCode.INTENT_UNRESOLVED, "No activity matched the intent")
      } else {
        D1ExecuteResult.succeeded()
      }
    }
    val server = WatchingApiServer(
      snapshotProvider = { snapshot(cw = 1, rec = 1, ready = true) },
      launcherVersion = "1.0",
      port = 0,
      token = "dvt_test_token",
      stepExecutor = executor,
      nowMs = { 1_798_700_000_000L },
    )
    assertTrue(server.start())
    val port = server.boundPort!!
    val step = """{"id":"s1","target":"tv-living","op":"open_intent","params":{"uri":"https://www.youtube.com/watch?v=abc123","package":"com.google.android.youtube.tv"}}""".trimIndent()
    val bearer = mapOf("Authorization" to "Bearer dvt_test_token")
    try {
      // Loopback reads stay anonymous (S4 keeps them), so the desktop shell is unaffected.
      assertEquals(200, httpGet(port, "/v1/watching?limit=1").first)

      // S3: /d1/* always needs the token — even on loopback.
      val (anonymous, anonymousHeaders, anonymousBody) = httpPost(port, "/d1/execute", step)
      assertEquals(401, anonymous)
      assertTrue(String(anonymousBody).contains("\"code\":\"UNAUTHORIZED\""))
      assertTrue(anonymousHeaders["www-authenticate"]!!.startsWith("Bearer"))
      assertEquals(401, httpPost(port, "/d1/execute", step, mapOf("Authorization" to "Bearer wrong")).first)
      assertEquals(401, httpPost(port, "/d1/execute", step, mapOf("Authorization" to "dvt_test_token")).first)
      assertNull(seen.get())

      // A valid step runs through the executor and reports succeeded.
      val (okStatus, _, okBody) = httpPost(port, "/d1/execute", step, bearer)
      assertEquals(200, okStatus)
      assertEquals("{\"status\":\"succeeded\"}", String(okBody, Charsets.UTF_8))
      assertEquals("https://www.youtube.com/watch?v=abc123", seen.get()?.uri)
      assertEquals("com.google.android.youtube.tv", seen.get()?.packageName)

      // Unresolvable target app → failed with the code §2.5.8 asks for.
      val missing = "{\"op\":\"open_intent\",\"params\":{\"package\":\"com.missing.app\"}}"
      val (missingStatus, _, missingBody) = httpPost(port, "/d1/execute", missing, bearer)
      assertEquals(200, missingStatus)
      assertTrue(String(missingBody).contains("\"status\":\"failed\""))
      assertTrue(String(missingBody).contains("\"code\":\"INTENT_UNRESOLVED\""))

      // Other ops and broken bodies are request errors, not executor calls.
      val (otherOp, _, otherOpBody) = httpPost(port, "/d1/execute", "{\"op\":\"select_input\",\"params\":{}}", bearer)
      assertEquals(400, otherOp)
      assertTrue(String(otherOpBody).contains("UNSUPPORTED_OP"))
      val (badJson, _, badJsonBody) = httpPost(port, "/d1/execute", "not json", bearer)
      assertEquals(400, badJson)
      assertTrue(String(badJsonBody).contains("INVALID_REQUEST"))

      // Method routing: GET /d1/execute → 405, POST on a read endpoint → 405.
      val (getExecute, getExecuteHeaders, _) = httpGet(port, "/d1/execute", bearer)
      assertEquals(405, getExecute)
      assertEquals("POST", getExecuteHeaders["allow"])
      val (postWatching, postWatchingHeaders, _) = httpPost(port, "/v1/watching", "{}", bearer)
      assertEquals(405, postWatching)
      assertEquals("GET", postWatchingHeaders["allow"])
    } finally {
      server.stop()
    }
  }

  @Test
  fun `a stopped server frees its port for an immediate rebind`() {
    // Settings changes rebind the listening socket right away; the old accept loop must leave
    // accept() before the next start(), otherwise the port stays busy and the API goes dark.
    val first = WatchingApiServer(
      snapshotProvider = { snapshot(cw = 1, rec = 1, ready = true) },
      launcherVersion = "1.0",
      port = 0,
      nowMs = { 1_798_700_000_000L },
    )
    assertTrue(first.start())
    val port = first.boundPort!!
    assertEquals(200, httpGet(port, "/v1/health").first)

    first.stop()
    val second = WatchingApiServer(
      snapshotProvider = { snapshot(cw = 1, rec = 1, ready = true) },
      launcherVersion = "1.0",
      port = port,
      token = "dvt_rebind",
      nowMs = { 1_798_700_000_000L },
    )
    assertTrue("the released port must be bindable right after stop()", second.start())
    try {
      assertEquals(200, httpGet(port, "/v1/health").first)
      assertEquals(200, httpGet(port, "/v1/watching?limit=1", mapOf("Authorization" to "Bearer dvt_rebind")).first)
    } finally {
      second.stop()
    }
  }

  @Test
  fun `non loopback bind requires a token for reads and refuses to start without one`() {
    val anonymousServer = WatchingApiServer(
      snapshotProvider = { snapshot(cw = 1, rec = 1, ready = true) },
      launcherVersion = "1.0",
      host = "0.0.0.0",
      port = 0,
    )
    assertFalse(anonymousServer.start())
    assertNull(anonymousServer.boundPort)

    val lanServer = WatchingApiServer(
      snapshotProvider = { snapshot(cw = 1, rec = 1, ready = true) },
      launcherVersion = "1.0",
      host = "0.0.0.0",
      port = 0,
      token = "dvt_lan_token",
      nowMs = { 1_798_700_000_000L },
    )
    assertTrue(lanServer.start())
    val port = lanServer.boundPort!!
    val bearer = mapOf("Authorization" to "Bearer dvt_lan_token")
    try {
      // S2: health stays anonymous on the LAN.
      assertEquals(200, httpGet(port, "/v1/health").first)
      // S4: reads off-device need the token.
      assertEquals(401, httpGet(port, "/v1/watching?limit=1").first)
      assertEquals(401, httpGet(port, "/v1/assets/0123456789abcdef01234567.png").first)
      assertEquals(200, httpGet(port, "/v1/watching?limit=1", bearer).first)
    } finally {
      lanServer.stop()
    }
  }

  // ---------------------------------------------------------------------------------------------
  // Helpers
  // ---------------------------------------------------------------------------------------------

  private fun extractFirstItem(sectionJson: String): String? {
    val itemsStart = sectionJson.indexOf("\"items\":[")
    if (itemsStart < 0) return null
    var index = itemsStart + "\"items\":[".length
    if (index >= sectionJson.length || sectionJson[index] != '{') return null
    var depth = 0
    var inString = false
    var escaped = false
    val start = index
    while (index < sectionJson.length) {
      val ch = sectionJson[index]
      if (inString) {
        if (escaped) escaped = false
        else if (ch == '\\') escaped = true
        else if (ch == '"') inString = false
      } else {
        when (ch) {
          '"' -> inString = true
          '{' -> depth++
          '}' -> {
            depth--
            if (depth == 0) return sectionJson.substring(start, index + 1)
          }
        }
      }
      index++
    }
    return null
  }

  private fun idsInSection(json: String, sectionId: String): List<String> {
    val start = json.indexOf("\"id\":\"$sectionId\"")
    if (start < 0) return emptyList()
    val itemsStart = json.indexOf("\"items\":[", start)
    if (itemsStart < 0) return emptyList()
    val bodyStart = itemsStart + "\"items\":[".length
    val sectionEnd = if (sectionId == "continue-watching") {
      json.indexOf("\"id\":\"recommended\"", bodyStart).let { if (it < 0) json.length else it }
    } else {
      json.length
    }
    val region = json.substring(bodyStart, sectionEnd)
    return Regex("\"id\":\"([^\"]+)\"").findAll(region).map { it.groupValues[1] }.toList()
  }
}
