package com.speedtv.launcher.runtime.data.gallery

import java.io.BufferedInputStream
import java.io.BufferedOutputStream
import java.io.ByteArrayOutputStream
import java.io.File
import java.io.FileInputStream
import java.io.IOException
import java.io.InputStream
import java.io.OutputStream
import java.net.Inet4Address
import java.net.InetSocketAddress
import java.net.NetworkInterface
import java.net.ServerSocket
import java.net.Socket
import java.net.SocketException
import java.net.URLDecoder
import java.util.Collections
import java.util.Locale
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.ExecutorService
import java.util.concurrent.Executors
import java.util.concurrent.ThreadFactory
import java.util.concurrent.atomic.AtomicInteger
import kotlinx.coroutines.runBlocking
import org.json.JSONArray
import org.json.JSONObject

/**
 * Embedded LAN upload server for the Gallery.
 *
 * Binds a raw [ServerSocket] to `0.0.0.0` starting at [preferredPort] (8765) and walking up to
 * the next free port when the preferred one is busy. Phones on the same Wi-Fi network open the
 * served page at `http://<tv-ip>:<port>/` and upload photos; the page `PUT`s each file as raw
 * bytes to `/upload?name=<encoded>` so no multipart parser is needed.
 *
 * Routes:
 *  - `GET /`                       mobile upload page ("Speed TV Gallery")
 *  - `PUT|POST /upload?name=...`   raw image bytes as request body -> [GalleryStore.savePhoto]
 *  - `GET /api/photos`             JSON `{ ok, count, photos: [{ id, name, addedAtMs, sizeBytes, displayUrl }] }`
 *  - `GET /api/photo?id=..&kind=display|original`  image bytes for the phone preview grid
 *  - `DELETE /api/photos?id=...`   removes a photo
 *
 * Every request is handled on its own pooled daemon thread and every failure is turned into a
 * JSON error response, so malformed traffic can never crash the launcher.
 */
class GalleryUploadServer(
  private val store: GalleryStore,
  private val preferredPort: Int = DEFAULT_PORT,
  private val maxUploadBytes: Long = GalleryStore.MAX_UPLOAD_BYTES,
  private val portAttempts: Int = PORT_ATTEMPTS,
) {
  private val lifecycleLock = Any()
  private val clients: MutableSet<Socket> = Collections.newSetFromMap(ConcurrentHashMap<Socket, Boolean>())

  @Volatile private var serverSocket: ServerSocket? = null
  @Volatile private var acceptThread: Thread? = null
  @Volatile private var executor: ExecutorService? = null

  /** The bound port while running, or `null` when stopped. */
  @Volatile
  var port: Int? = null
    private set

  val isRunning: Boolean
    get() = port != null

  /**
   * Starts accepting connections. Returns the bound port, or `null` if no port in the attempted
   * range could be bound. Calling [start] while already running is a no-op that returns the
   * current port. Blocking only for the bind itself; the accept loop runs on a background thread.
   */
  fun start(): Int? {
    synchronized(lifecycleLock) {
      serverSocket?.let { existing -> if (!existing.isClosed) return port }
      val bound = bindFirstAvailable(preferredPort, portAttempts) ?: return null
      val pool = Executors.newCachedThreadPool(object : ThreadFactory {
        private val counter = AtomicInteger(1)
        override fun newThread(runnable: Runnable): Thread =
          Thread(runnable, "GalleryUploadClient-${counter.getAndIncrement()}").apply { isDaemon = true }
      })
      serverSocket = bound
      executor = pool
      port = bound.localPort
      acceptThread = Thread({ acceptLoop(bound, pool) }, "GalleryUploadServer-accept").apply {
        isDaemon = true
        start()
      }
      return port
    }
  }

  /** Stops the server, closes the listening socket and any in-flight client connections. */
  fun stop() {
    val server: ServerSocket?
    val thread: Thread?
    val pool: ExecutorService?
    synchronized(lifecycleLock) {
      server = serverSocket
      thread = acceptThread
      pool = executor
      serverSocket = null
      acceptThread = null
      executor = null
      port = null
    }
    runCatching { server?.close() }
    // Unblock handlers that are waiting on a slow client (reads fail, handler exits cleanly).
    clients.toList().forEach { runCatching { it.close() } }
    clients.clear()
    pool?.shutdownNow()
    if (thread != null && thread !== Thread.currentThread()) {
      runCatching { thread.join(1500) }
    }
  }

  /** Local IPv4 addresses a phone on the same network could use to reach this TV. */
  fun localAddresses(): List<String> = localIpv4Addresses()

  /** Full upload page URLs for every LAN IPv4 address while running; empty when stopped. */
  fun uploadUrls(): List<String> {
    val boundPort = port ?: return emptyList()
    return formatUploadUrls(localIpv4Addresses(), boundPort)
  }

  /** Primary URL to show on the TV, or `null` when stopped or not on a network. */
  fun uploadUrl(): String? = uploadUrls().firstOrNull()

  private fun bindFirstAvailable(startPort: Int, attempts: Int): ServerSocket? {
    val ports: List<Int> = if (startPort <= 0) {
      listOf(0) // let the OS pick an ephemeral port
    } else {
      (startPort until startPort + attempts.coerceAtLeast(1)).filter { it in 1..65535 }
    }
    for (candidate in ports) {
      val socket = ServerSocket()
      try {
        socket.reuseAddress = true
        socket.bind(InetSocketAddress("0.0.0.0", candidate), BACKLOG)
        return socket
      } catch (e: Exception) {
        runCatching { socket.close() }
      }
    }
    return null
  }

  private fun acceptLoop(server: ServerSocket, pool: ExecutorService) {
    while (!server.isClosed) {
      val client = try {
        server.accept()
      } catch (e: SocketException) {
        break
      } catch (e: IOException) {
        if (server.isClosed) break
        continue
      }
      clients += client
      try {
        pool.execute {
          try {
            handleClient(client)
          } catch (_: Throwable) {
            // A misbehaving client must never take down the accept loop or the process.
          } finally {
            clients -= client
            runCatching { client.close() }
          }
        }
      } catch (_: Throwable) {
        clients -= client
        runCatching { client.close() }
      }
    }
  }

  private fun handleClient(socket: Socket) {
    runCatching { socket.soTimeout = CLIENT_READ_TIMEOUT_MS }
    runCatching { socket.tcpNoDelay = true }
    val input = BufferedInputStream(socket.getInputStream())
    val output = BufferedOutputStream(socket.getOutputStream())

    val headerLines = readHeaders(input)
    if (headerLines.isNullOrEmpty()) {
      respondJson(output, 400, errorJson("Malformed or incomplete HTTP request"))
      return
    }
    val requestParts = headerLines.first().trim().split(' ').filter { it.isNotEmpty() }
    if (requestParts.size < 2) {
      respondJson(output, 400, errorJson("Malformed request line"))
      return
    }
    val method = requestParts[0].uppercase(Locale.ROOT)
    val target = normalizeTarget(requestParts[1])
    val path = target.substringBefore('?')
    val query = parseQueryString(target.substringAfter('?', ""))

    val headers = HashMap<String, String>()
    for (index in 1 until headerLines.size) {
      val line = headerLines[index]
      val colon = line.indexOf(':')
      if (colon <= 0) continue
      headers[line.substring(0, colon).trim().lowercase(Locale.ROOT)] = line.substring(colon + 1).trim()
    }

    when {
      method == "OPTIONS" -> respondEmpty(output, 204, mapOf("Allow" to "GET, PUT, POST, DELETE, OPTIONS"))
      method == "GET" && (path == "/" || path == "/index.html") -> serveIndex(output)
      method == "GET" && path == "/favicon.ico" -> respondEmpty(output, 204)
      method == "GET" && (path == "/api/photos" || path == "/api/photos/") -> servePhotoList(output)
      method == "GET" && path == "/api/photo" -> servePhotoFile(output, query)
      (method == "PUT" || method == "POST") && (path == "/upload" || path == "/upload/") ->
        serveUpload(output, query, headers, input)
      method == "DELETE" && (path == "/api/photos" || path == "/api/photos/") -> serveDelete(output, query)
      else -> respondJson(output, 404, errorJson("Not found"))
    }
  }

  private fun serveIndex(output: OutputStream) {
    respond(output, 200, "text/html; charset=utf-8", INDEX_HTML.toByteArray(Charsets.UTF_8))
  }

  private fun servePhotoList(output: OutputStream) {
    val photos = runBlocking { store.listPhotos() }
    val array = JSONArray()
    for (photo in photos) array.put(photoJson(photo))
    val body = JSONObject()
      .put("ok", true)
      .put("count", photos.size)
      .put("photos", array)
      .toString()
    respondJson(output, 200, body)
  }

  private fun servePhotoFile(output: OutputStream, query: Map<String, String>) {
    val id = query["id"]
    if (id.isNullOrBlank() || !GalleryStore.isValidPhotoId(id)) {
      respondJson(output, 400, errorJson("Missing or invalid photo id"))
      return
    }
    val photo = runBlocking { store.listPhotos() }.firstOrNull { it.id == id }
    if (photo == null) {
      respondJson(output, 404, errorJson("Photo not found"))
      return
    }
    val wantsOriginal = query["kind"] == "original"
    val file = if (wantsOriginal) photo.originalFile else photo.displayFile
    if (!file.isFile) {
      respondJson(output, 404, errorJson("Photo file not found"))
      return
    }
    val contentType = if (wantsOriginal) contentTypeFor(file.name) else "image/jpeg"
    respondFile(output, 200, contentType, file)
  }

  private fun serveUpload(
    output: OutputStream,
    query: Map<String, String>,
    headers: Map<String, String>,
    input: InputStream,
  ) {
    val declaredLength = headers["content-length"]?.toLongOrNull()
    if (declaredLength == null) {
      if (headers["content-length"] != null) {
        respondJson(output, 400, errorJson("Invalid Content-Length header"))
      } else {
        respondJson(output, 411, errorJson("Content-Length is required (chunked uploads are not supported)"))
      }
      return
    }
    if (declaredLength < 0L) {
      respondJson(output, 400, errorJson("Invalid Content-Length header"))
      return
    }
    if (declaredLength > maxUploadBytes) {
      respondJson(output, 413, errorJson("Photo is too large (limit ${maxUploadBytes / (1024 * 1024)} MB)"))
      return
    }
    if (headers["expect"]?.contains("100-continue", ignoreCase = true) == true) {
      // Some HTTP clients wait for this before sending a larger body.
      output.write("HTTP/1.1 100 Continue\r\n\r\n".toByteArray(Charsets.US_ASCII))
      output.flush()
    }

    val name = query["name"] ?: "photo.jpg"
    val photo = try {
      runBlocking { store.savePhoto(BoundedInputStream(input, declaredLength), name) }
    } catch (e: GalleryException) {
      respondJson(output, statusFor(e.kind), errorJson(e.message ?: "Upload failed"))
      return
    } catch (e: Throwable) {
      respondJson(output, 500, errorJson("Upload failed"))
      return
    }
    val body = JSONObject()
      .put("ok", true)
      .put("photo", photoJson(photo))
      .toString()
    respondJson(output, 201, body)
  }

  private fun serveDelete(output: OutputStream, query: Map<String, String>) {
    val id = query["id"]
    if (id.isNullOrBlank() || !GalleryStore.isValidPhotoId(id)) {
      respondJson(output, 400, errorJson("Missing or invalid photo id"))
      return
    }
    val deleted = runBlocking { store.deletePhoto(id) }
    if (deleted) {
      respondJson(output, 200, JSONObject().put("ok", true).put("deleted", true).put("id", id).toString())
    } else {
      respondJson(output, 404, errorJson("Photo not found"))
    }
  }

  private fun photoJson(photo: GalleryPhoto): JSONObject = JSONObject()
    .put("id", photo.id)
    .put("name", photo.name ?: "photo")
    .put("addedAtMs", photo.addedAtMs)
    .put("sizeBytes", photo.originalFile.length())
    .put("displayUrl", "/api/photo?id=${photo.id}&kind=display")

  private fun statusFor(kind: GalleryException.Kind): Int = when (kind) {
    GalleryException.Kind.EMPTY -> 400
    GalleryException.Kind.TOO_LARGE -> 413
    GalleryException.Kind.NOT_AN_IMAGE -> 415
    GalleryException.Kind.STORAGE -> 500
  }

  private fun errorJson(message: String): String =
    JSONObject().put("ok", false).put("error", message).toString()

  private fun respondJson(output: OutputStream, status: Int, json: String) {
    respond(output, status, "application/json; charset=utf-8", json.toByteArray(Charsets.UTF_8))
  }

  private fun respondEmpty(output: OutputStream, status: Int, extraHeaders: Map<String, String> = emptyMap()) {
    respond(output, status, "text/plain; charset=utf-8", ByteArray(0), extraHeaders)
  }

  private fun respond(
    output: OutputStream,
    status: Int,
    contentType: String,
    body: ByteArray,
    extraHeaders: Map<String, String> = emptyMap(),
  ) {
    output.write(
      responseHead(status, contentType, body.size.toLong(), extraHeaders),
    )
    if (body.isNotEmpty()) output.write(body)
    output.flush()
  }

  private fun respondFile(output: OutputStream, status: Int, contentType: String, file: File) {
    val length = file.length()
    output.write(responseHead(status, contentType, length, emptyMap()))
    FileInputStream(file).use { stream -> stream.copyTo(output, COPY_BUFFER_BYTES) }
    output.flush()
  }

  private fun responseHead(
    status: Int,
    contentType: String,
    contentLength: Long,
    extraHeaders: Map<String, String>,
  ): ByteArray {
    val head = buildString {
      append("HTTP/1.1 ").append(status).append(' ').append(reasonPhrase(status)).append("\r\n")
      append("Content-Type: ").append(contentType).append("\r\n")
      append("Content-Length: ").append(contentLength).append("\r\n")
      append("Cache-Control: no-store\r\n")
      append("X-Content-Type-Options: nosniff\r\n")
      append("Connection: close\r\n")
      for ((name, value) in extraHeaders) append(name).append(": ").append(value).append("\r\n")
      append("\r\n")
    }
    return head.toByteArray(Charsets.UTF_8)
  }

  private fun reasonPhrase(status: Int): String = when (status) {
    200 -> "OK"
    201 -> "Created"
    204 -> "No Content"
    400 -> "Bad Request"
    404 -> "Not Found"
    405 -> "Method Not Allowed"
    411 -> "Length Required"
    413 -> "Payload Too Large"
    415 -> "Unsupported Media Type"
    500 -> "Internal Server Error"
    else -> "OK"
  }

  private fun normalizeTarget(rawTarget: String): String {
    if (!rawTarget.startsWith("http://", ignoreCase = true) && !rawTarget.startsWith("https://", ignoreCase = true)) {
      return rawTarget
    }
    val afterScheme = rawTarget.substringAfter("://")
    val slash = afterScheme.indexOf('/')
    return if (slash < 0) "/" else afterScheme.substring(slash)
  }

  private fun contentTypeFor(fileName: String): String = when (fileName.substringAfterLast('.', "").lowercase(Locale.ROOT)) {
    "jpg", "jpeg" -> "image/jpeg"
    "png" -> "image/png"
    "webp" -> "image/webp"
    "gif" -> "image/gif"
    "bmp" -> "image/bmp"
    "heic", "heif" -> "image/heic"
    "avif" -> "image/avif"
    else -> "application/octet-stream"
  }

  companion object {
    private const val BACKLOG = 50
    private const val CLIENT_READ_TIMEOUT_MS = 30_000
    private const val COPY_BUFFER_BYTES = 64 * 1024
    const val DEFAULT_PORT = 8765
    const val PORT_ATTEMPTS = 10
    const val MAX_HEADER_BYTES = 16 * 1024

    /** Mobile upload page served at `GET /`. Kept free of `$` so it is safe inside a raw string. */
    val INDEX_HTML: String = """
<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
<meta name="theme-color" content="#090b0b">
<title>Speed TV Gallery</title>
<style>
  :root { color-scheme: dark; --bg: #090b0b; --surface: #151919; --line: #2a2e2d; --text: #f0f0ec; --muted: #929995; --red: #c8102e; --ok: #7ad69a; }
  * { box-sizing: border-box; -webkit-tap-highlight-color: transparent; }
  body { margin: 0; background: var(--bg); color: var(--text); font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif; line-height: 1.45; }
  main { max-width: 780px; margin: 0 auto; padding: 22px 16px 48px; }
  .eyebrow { font-family: ui-monospace, "SFMono-Regular", Menlo, Consolas, monospace; font-size: 12px; letter-spacing: .18em; color: var(--muted); }
  h1 { margin: 2px 0 4px; font-size: 34px; line-height: 1.1; font-weight: 800; letter-spacing: .01em; }
  h2 { margin: 0; font-size: 15px; font-weight: 600; letter-spacing: .04em; text-transform: uppercase; color: var(--muted); }
  .sub { margin: 0 0 18px; color: var(--muted); font-size: 15px; }
  .card { background: var(--surface); border: 1px solid var(--line); border-radius: 20px; padding: 16px; margin-bottom: 26px; }
  .pick { display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 4px; min-height: 116px; border: 1.5px dashed #4a504e; border-radius: 16px; cursor: pointer; text-align: center; padding: 16px; transition: border-color .15s, background .15s; }
  .pick:active, .pick:hover { border-color: var(--red); background: #1a1e1e; }
  .pick-title { font-size: 20px; font-weight: 700; }
  .pick-sub { font-size: 13px; color: var(--muted); }
  .progress { height: 6px; border-radius: 999px; background: #232727; margin-top: 14px; overflow: hidden; }
  .progress > div { height: 100%; width: 0%; background: var(--red); transition: width .15s linear; }
  .status { margin-top: 12px; font-size: 14px; color: var(--text); }
  .status.error { color: #ff8d99; }
  .log { list-style: none; margin: 10px 0 0; padding: 0; font-size: 13px; display: grid; gap: 4px; }
  .log li { color: var(--muted); overflow-wrap: anywhere; }
  .log li.ok { color: var(--ok); }
  .log li.fail { color: #ff8d99; }
  .row { display: flex; align-items: center; justify-content: space-between; margin-bottom: 10px; }
  .ghost { background: transparent; border: 1px solid var(--line); color: var(--text); border-radius: 999px; padding: 8px 16px; font-size: 14px; cursor: pointer; }
  .ghost:active { background: #1a1e1e; }
  .empty { color: var(--muted); font-size: 15px; padding: 22px 0; }
  .grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 10px; }
  @media (min-width: 560px) { .grid { grid-template-columns: repeat(3, minmax(0, 1fr)); } }
  .tile { background: var(--surface); border: 1px solid var(--line); border-radius: 14px; overflow: hidden; }
  .tile img { display: block; width: 100%; aspect-ratio: 4 / 3; object-fit: cover; background: #0f1111; }
  .meta { display: flex; align-items: center; gap: 8px; padding: 8px 10px; }
  .name { flex: 1; min-width: 0; font-size: 13px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .del { flex: none; background: transparent; border: 1px solid var(--line); color: #ff8d99; border-radius: 999px; padding: 5px 11px; font-size: 12px; cursor: pointer; }
  .del:active { background: #2a1618; }
</style>
</head>
<body>
<main>
  <header>
    <div class="eyebrow">SPEED TV</div>
    <h1>Gallery</h1>
    <p class="sub">Pick photos on this phone and they appear on the TV. Keep this page open while uploading.</p>
  </header>
  <section class="card">
    <label class="pick" for="files">
      <span class="pick-title">Choose photos</span>
      <span class="pick-sub">JPEG, PNG, WebP and more &middot; up to 25 MB each</span>
    </label>
    <input id="files" type="file" accept="image/*" multiple hidden>
    <div id="progressWrap" class="progress" hidden><div id="bar"></div></div>
    <div id="status" class="status" role="status" aria-live="polite">No uploads yet.</div>
    <ol id="log" class="log"></ol>
  </section>
  <section>
    <div class="row">
      <h2>On the TV</h2>
      <button id="refresh" class="ghost" type="button">Refresh</button>
    </div>
    <div id="empty" class="empty" hidden>No photos on the TV yet.</div>
    <div id="grid" class="grid"></div>
  </section>
</main>
<script>
(function () {
  'use strict';
  var MAX_BYTES = 25 * 1024 * 1024;
  var input = document.getElementById('files');
  var bar = document.getElementById('bar');
  var progressWrap = document.getElementById('progressWrap');
  var statusEl = document.getElementById('status');
  var log = document.getElementById('log');
  var grid = document.getElementById('grid');
  var empty = document.getElementById('empty');
  var refresh = document.getElementById('refresh');
  var busy = false;

  function setStatus(text, isError) {
    statusEl.textContent = text;
    statusEl.className = 'status' + (isError ? ' error' : '');
  }

  function addLog(text, cls) {
    var li = document.createElement('li');
    li.textContent = text;
    if (cls) li.className = cls;
    log.appendChild(li);
  }

  function formatSize(bytes) {
    if (bytes >= 1048576) return (bytes / 1048576).toFixed(1) + ' MB';
    if (bytes >= 1024) return Math.round(bytes / 1024) + ' KB';
    return bytes + ' B';
  }

  function uploadOne(file, onProgress) {
    return new Promise(function (resolve) {
      var xhr = new XMLHttpRequest();
      xhr.open('PUT', '/upload?name=' + encodeURIComponent(file.name || 'photo.jpg'));
      xhr.setRequestHeader('Content-Type', 'application/octet-stream');
      xhr.upload.onprogress = function (e) {
        if (e.lengthComputable && e.total > 0) onProgress(e.loaded / e.total);
      };
      xhr.onload = function () {
        var message = '';
        try {
          var data = JSON.parse(xhr.responseText);
          message = data.error || (data.photo && data.photo.name) || '';
        } catch (err) { message = ''; }
        resolve({ ok: xhr.status >= 200 && xhr.status < 300, status: xhr.status, message: message });
      };
      xhr.onerror = function () { resolve({ ok: false, status: 0, message: 'Network error' }); };
      xhr.onabort = function () { resolve({ ok: false, status: 0, message: 'Upload cancelled' }); };
      xhr.send(file);
    });
  }

  function uploadFiles(fileList) {
    var files = Array.prototype.slice.call(fileList);
    if (!files.length || busy) return;
    busy = true;
    log.textContent = '';
    progressWrap.hidden = false;
    bar.style.width = '0%';
    var failed = 0;
    var index = 0;

    function finish() {
      busy = false;
      input.value = '';
      var okCount = files.length - failed;
      if (failed === 0) {
        setStatus('Uploaded ' + okCount + ' photo' + (okCount === 1 ? '' : 's') + ' to the TV.', false);
      } else {
        setStatus('Uploaded ' + okCount + ' of ' + files.length + '. ' + failed + ' failed.', true);
      }
      setTimeout(function () { progressWrap.hidden = true; bar.style.width = '0%'; }, 1400);
      loadPhotos();
    }

    function next() {
      if (index >= files.length) { finish(); return; }
      var file = files[index];
      var label = file.name || 'photo.jpg';
      if (file.size > MAX_BYTES) {
        failed++;
        index++;
        addLog(label + ' \u2014 too large (' + formatSize(file.size) + ', limit 25 MB)', 'fail');
        bar.style.width = ((index / files.length) * 100).toFixed(1) + '%';
        next();
        return;
      }
      var current = index;
      setStatus('Uploading ' + (current + 1) + ' of ' + files.length + ': ' + label, false);
      uploadOne(file, function (fraction) {
        bar.style.width = (((current + fraction) / files.length) * 100).toFixed(1) + '%';
      }).then(function (result) {
        index++;
        if (result.ok) {
          addLog(label + ' \u2014 uploaded', 'ok');
        } else {
          failed++;
          addLog(label + ' \u2014 ' + (result.message || ('failed (' + result.status + ')')), 'fail');
        }
        bar.style.width = ((index / files.length) * 100).toFixed(1) + '%';
        next();
      });
    }

    next();
  }

  function deletePhoto(id, name) {
    if (!window.confirm('Delete "' + name + '" from the TV?')) return;
    fetch('/api/photos?id=' + encodeURIComponent(id), { method: 'DELETE' })
      .then(function (r) {
        return r.json().then(function (data) { return { ok: r.ok, data: data }; });
      })
      .then(function (res) {
        if (!res.ok) throw new Error((res.data && res.data.error) || 'Delete failed');
        loadPhotos();
      })
      .catch(function (e) { setStatus('Delete failed: ' + e.message, true); });
  }

  function loadPhotos() {
    fetch('/api/photos', { cache: 'no-store' })
      .then(function (r) {
        if (!r.ok) throw new Error('HTTP ' + r.status);
        return r.json();
      })
      .then(function (data) {
        var photos = data.photos || [];
        grid.textContent = '';
        empty.hidden = photos.length > 0;
        photos.forEach(function (photo) {
          var tile = document.createElement('div');
          tile.className = 'tile';
          var img = document.createElement('img');
          img.loading = 'lazy';
          img.alt = photo.name || 'Photo';
          img.src = '/api/photo?id=' + encodeURIComponent(photo.id) + '&v=' + encodeURIComponent(String(photo.addedAtMs || 0));
          var meta = document.createElement('div');
          meta.className = 'meta';
          var name = document.createElement('span');
          name.className = 'name';
          name.textContent = photo.name || 'photo';
          var del = document.createElement('button');
          del.type = 'button';
          del.className = 'del';
          del.textContent = 'Delete';
          del.addEventListener('click', function () { deletePhoto(photo.id, photo.name || 'photo'); });
          meta.appendChild(name);
          meta.appendChild(del);
          tile.appendChild(img);
          tile.appendChild(meta);
          grid.appendChild(tile);
        });
      })
      .catch(function (e) { setStatus('Could not load gallery: ' + e.message, true); });
  }

  input.addEventListener('change', function () { uploadFiles(input.files); });
  refresh.addEventListener('click', loadPhotos);
  loadPhotos();
  setInterval(function () {
    if (!busy && document.visibilityState === 'visible') loadPhotos();
  }, 8000);
})();
</script>
</body>
</html>
    """.trimIndent()
  }
}

/**
 * Decodes a URL query string (`a=1&b=hello%20world`) into a map. The first occurrence of a key
 * wins; malformed percent-escapes are kept verbatim instead of throwing.
 */
fun parseQueryString(query: String): Map<String, String> {
  if (query.isEmpty()) return emptyMap()
  val result = LinkedHashMap<String, String>()
  for (pair in query.split('&')) {
    if (pair.isEmpty()) continue
    val rawKey = pair.substringBefore('=')
    val rawValue = if (pair.contains('=')) pair.substringAfter('=') else ""
    val key = urlDecode(rawKey)
    if (key.isEmpty() || result.containsKey(key)) continue
    result[key] = urlDecode(rawValue)
  }
  return result
}

/** Escapes text for safe interpolation into HTML text or a double-quoted attribute. */
fun htmlEscape(text: String): String {
  if (text.none { it == '&' || it == '<' || it == '>' || it == '"' || it == '\'' }) return text
  return buildString(text.length + 16) {
    for (ch in text) {
      when (ch) {
        '&' -> append("&amp;")
        '<' -> append("&lt;")
        '>' -> append("&gt;")
        '"' -> append("&quot;")
        '\'' -> append("&#39;")
        else -> append(ch)
      }
    }
  }
}

/**
 * Non-loopback IPv4 addresses of this device's active network interfaces, Wi-Fi/Ethernet LAN
 * addresses (192.168.x.x, 10.x.x.x) first. Returns an empty list when offline.
 */
fun localIpv4Addresses(): List<String> = runCatching {
  val result = ArrayList<String>()
  val interfaces = NetworkInterface.getNetworkInterfaces()?.toList().orEmpty()
  for (networkInterface in interfaces) {
    val usable = runCatching { networkInterface.isUp && !networkInterface.isLoopback }.getOrDefault(false)
    if (!usable) continue
    for (address in networkInterface.inetAddresses.toList()) {
      if (address !is Inet4Address) continue
      if (address.isLoopbackAddress || address.isLinkLocalAddress) continue
      val host = address.hostAddress ?: continue
      if (host !in result) result += host
    }
  }
  result.sortedWith(
    compareBy<String> { host ->
      when {
        host.startsWith("192.168.") -> 0
        host.startsWith("10.") -> 1
        else -> 2
      }
    },
  )
}.getOrDefault(emptyList())

/** Formats `http://<address>:<port>` URLs for the given addresses. */
fun formatUploadUrls(addresses: List<String>, port: Int): List<String> =
  addresses.map { "http://$it:$port" }

private fun urlDecode(value: String): String = try {
  URLDecoder.decode(value, "UTF-8")
} catch (e: IllegalArgumentException) {
  value
}

/** Reads bytes from [source] but never more than [remaining] so the body cannot overrun. */
private class BoundedInputStream(
  private val source: InputStream,
  private var remaining: Long,
) : InputStream() {
  override fun read(): Int {
    if (remaining <= 0L) return -1
    val value = source.read()
    if (value >= 0) remaining--
    return value
  }

  override fun read(buffer: ByteArray, offset: Int, length: Int): Int {
    if (length == 0) return 0
    if (remaining <= 0L) return -1
    val toRead = minOf(length.toLong(), remaining).toInt()
    val read = source.read(buffer, offset, toRead)
    if (read > 0) remaining -= read
    return read
  }
}

/** Reads up to [GalleryUploadServer.MAX_HEADER_BYTES] until the blank line ending the headers. */
private fun readHeaders(input: InputStream): List<String>? {
  val buffer = ByteArrayOutputStream(512)
  var matched = 0
  while (buffer.size() < GalleryUploadServer.MAX_HEADER_BYTES) {
    val value = input.read()
    if (value < 0) return null
    buffer.write(value)
    matched = when {
      (matched == 0 || matched == 2) && value == '\r'.code -> matched + 1
      (matched == 1 || matched == 3) && value == '\n'.code -> matched + 1
      value == '\r'.code -> 1
      else -> 0
    }
    if (matched == 4) {
      return buffer.toString("UTF-8").split("\r\n").filter { it.isNotEmpty() }
    }
  }
  return null
}
