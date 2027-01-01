package com.speedtv.launcher.runtime.data.watchingapi

import com.speedtv.launcher.runtime.domain.model.MediaItem
import java.io.BufferedInputStream
import java.io.BufferedOutputStream
import java.io.ByteArrayOutputStream
import java.io.IOException
import java.net.InetAddress
import java.net.InetSocketAddress
import java.net.ServerSocket
import java.net.Socket
import java.net.SocketException
import java.net.URLDecoder
import java.util.concurrent.ExecutorService
import java.util.concurrent.Executors
import java.util.concurrent.ThreadFactory
import java.util.concurrent.atomic.AtomicInteger

/** Resolved image asset bytes served by `/v1/assets/<path>`. */
class WatchingAsset(val bytes: ByteArray, val contentType: String)

fun interface WatchingAssetResolver {
  /** Returns image bytes for a validated asset key, or null when unavailable. */
  fun resolve(assetPath: String): WatchingAsset?
}

/**
 * Lightweight loopback-only HTTP server exposing the Relay TV Watching API:
 *
 *  - GET /v1/health
 *  - GET /v1/watching?limit=20&cursor=
 *  - GET /v1/assets/<hash>.<ext>
 *
 * Binds ONLY to 127.0.0.1:8787 so the desktop UI reaches it through `adb forward`.
 * Pure JVM (no Android APIs) so the server can be exercised in unit tests on an ephemeral port.
 */
class WatchingApiServer(
  private val snapshotProvider: () -> WatchingApiSnapshot,
  private val assetResolver: WatchingAssetResolver? = null,
  private val launcherVersion: String = "0.1.0",
  private val host: String = WatchingApi.HOST,
  private val port: Int = WatchingApi.PORT,
  private val nowMs: () -> Long = { System.currentTimeMillis() },
  private val providerLabel: (MediaItem) -> String = { item -> WatchingApi.defaultProviderLabel(item) },
  private val onError: (Throwable) -> Unit = {},
) {
  private val lock = Any()
  @Volatile private var serverSocket: ServerSocket? = null
  @Volatile private var acceptThread: Thread? = null
  @Volatile private var executor: ExecutorService? = null
  @Volatile private var actualPort: Int = -1

  /** The bound port while running, or null when stopped. Useful with `port = 0` in tests. */
  val boundPort: Int?
    get() = if (serverSocket?.isClosed == false) actualPort.takeIf { it > 0 } else null

  val isRunning: Boolean
    get() = serverSocket?.isClosed == false

  /** Starts the server. Idempotent; returns false when the port cannot be bound. */
  fun start(): Boolean = synchronized(lock) {
    if (isRunning) return true
    val socket = try {
      ServerSocket().apply {
        reuseAddress = true
        bind(InetSocketAddress(InetAddress.getByName(host), port), BACKLOG)
      }
    } catch (_: Exception) {
      return false
    }
    actualPort = socket.localPort
    serverSocket = socket
    val pool = Executors.newCachedThreadPool(daemonThreadFactory("watching-api-client"))
    executor = pool
    val thread = Thread({ acceptLoop(socket, pool) }, "watching-api-accept").apply {
      isDaemon = true
    }
    acceptThread = thread
    thread.start()
    true
  }

  /** Stops accepting connections and closes active client sockets. Idempotent. */
  fun stop() {
    val socket: ServerSocket?
    synchronized(lock) {
      socket = serverSocket
      serverSocket = null
      acceptThread?.interrupt()
      acceptThread = null
      executor?.shutdownNow()
      executor = null
      actualPort = -1
    }
    runCatching { socket?.close() }
  }

  private fun acceptLoop(socket: ServerSocket, pool: ExecutorService) {
    while (!socket.isClosed) {
      val client = try {
        socket.accept()
      } catch (_: SocketException) {
        break
      } catch (_: IOException) {
        if (socket.isClosed) break
        continue
      }
      try {
        pool.execute {
          try {
            handleClient(client)
          } catch (_: Throwable) {
            // Never let a bad client kill the accept loop.
          } finally {
            runCatching { client.close() }
          }
        }
      } catch (_: Throwable) {
        runCatching { client.close() }
      }
    }
  }

  private fun handleClient(socket: Socket) {
    runCatching { socket.soTimeout = CLIENT_TIMEOUT_MS }
    runCatching { socket.tcpNoDelay = true }
    val input = BufferedInputStream(socket.getInputStream())
    val output = BufferedOutputStream(socket.getOutputStream())
    val headerLines = readHeaders(input)
    if (headerLines.isNullOrEmpty()) {
      respondJson(output, 400, "Bad Request", watchingErrorJson("BAD_REQUEST", "Malformed HTTP request"))
      return
    }
    val parts = headerLines.first().trim().split(' ').filter { it.isNotEmpty() }
    if (parts.size < 2) {
      respondJson(output, 400, "Bad Request", watchingErrorJson("BAD_REQUEST", "Malformed request line"))
      return
    }
    val method = parts[0].uppercase()
    val target = parts[1]
    val headers = HashMap<String, String>()
    for (index in 1 until headerLines.size) {
      val line = headerLines[index]
      val colon = line.indexOf(':')
      if (colon > 0) {
        headers[line.substring(0, colon).trim().lowercase()] = line.substring(colon + 1).trim()
      }
    }
    val path = target.substringBefore('?').ifEmpty { "/" }
    val query = parseQuery(target.substringAfter('?', ""))

    if (method != "GET") {
      respondJson(
        output, 405, "Method Not Allowed",
        watchingErrorJson("METHOD_NOT_ALLOWED", "Only GET is supported"),
        extraHeaders = listOf("Allow: GET"),
      )
      return
    }

    try {
      when {
        path == "/v1/health" -> {
          respondJson(output, 200, "OK", watchingHealthJson(launcherVersion, nowMs()))
        }
        path == "/v1/watching" -> handleWatching(output, query, headers)
        path.startsWith(WatchingApi.ASSET_PATH_PREFIX) -> {
          handleAsset(output, path.removePrefix(WatchingApi.ASSET_PATH_PREFIX))
        }
        else -> respondJson(output, 404, "Not Found", watchingErrorJson("NOT_FOUND", "Not found"))
      }
    } catch (error: Throwable) {
      runCatching { onError(error) }
      runCatching {
        respondJson(output, 500, "Internal Server Error", watchingErrorJson("INTERNAL_ERROR", "Unexpected server error"))
      }
    }
  }

  private fun handleWatching(
    output: BufferedOutputStream,
    query: Map<String, String>,
    headers: Map<String, String>,
  ) {
    val snapshot = snapshotProvider()
    if (!snapshot.ready) {
      respondJson(
        output, 503, "Service Unavailable",
        watchingErrorJson("WATCHING_UNAVAILABLE", "Watching data is not ready"),
      )
      return
    }
    val limit = try {
      parseWatchingLimit(query["limit"])
    } catch (e: WatchingQueryException) {
      respondJson(output, 400, "Bad Request", watchingErrorJson(e.code, e.message ?: "Invalid limit"))
      return
    }
    val payload = try {
      buildWatchingPayload(
        snapshot = snapshot,
        limit = limit,
        cursor = query["cursor"],
        nowMs = nowMs(),
        providerLabel = providerLabel,
        assetBaseUrl = assetBaseUrlFor(headers["host"], actualPort.takeIf { it > 0 } ?: port),
      )
    } catch (e: WatchingQueryException) {
      respondJson(output, 400, "Bad Request", watchingErrorJson(e.code, e.message ?: "Invalid cursor"))
      return
    }
    val etag = "\"${payload.revision}\""
    val ifNoneMatch = headers["if-none-match"]
    if (ifNoneMatch != null && etagMatches(ifNoneMatch, etag)) {
      writeResponse(output, 304, "Not Modified", "application/json; charset=utf-8", ByteArray(0), listOf("ETag: $etag"))
      return
    }
    respondJson(output, 200, "OK", payload.json, extraHeaders = listOf("ETag: $etag"))
  }

  private fun handleAsset(output: BufferedOutputStream, assetPath: String) {
    if (assetPath.isEmpty() || assetPath.contains('/') || assetPath.contains('\\') || assetPath.contains("..") ||
      assetPath.contains('%') || !WatchingApi.ASSET_KEY_REGEX.matches(assetPath)
    ) {
      respondJson(output, 404, "Not Found", watchingErrorJson("ASSET_NOT_FOUND", "Asset not found"))
      return
    }
    val asset = assetResolver?.resolve(assetPath)
    if (asset == null) {
      respondJson(output, 404, "Not Found", watchingErrorJson("ASSET_NOT_FOUND", "Asset not found"))
      return
    }
    writeResponse(
      output, 200, "OK", asset.contentType, asset.bytes,
      extraHeaders = listOf("Cache-Control: public, max-age=3600"),
    )
  }

  private fun etagMatches(headerValue: String, etag: String): Boolean {
    val candidates = headerValue.split(',').map { it.trim() }
    return candidates.any { candidate ->
      val cleaned = candidate.removePrefix("W/").trim()
      cleaned == "*" || cleaned == etag
    }
  }

  private fun respondJson(
    output: BufferedOutputStream,
    status: Int,
    reason: String,
    json: String,
    extraHeaders: List<String> = emptyList(),
  ) {
    writeResponse(
      output, status, reason, "application/json; charset=utf-8",
      json.toByteArray(Charsets.UTF_8),
      extraHeaders = listOf("Cache-Control: no-store") + extraHeaders,
    )
  }

  private fun writeResponse(
    output: BufferedOutputStream,
    status: Int,
    reason: String,
    contentType: String,
    body: ByteArray,
    extraHeaders: List<String> = emptyList(),
  ) {
    val head = StringBuilder(256)
    head.append("HTTP/1.1 ").append(status).append(' ').append(reason).append("\r\n")
    head.append("Content-Type: ").append(contentType).append("\r\n")
    head.append("Content-Length: ").append(body.size).append("\r\n")
    head.append("Connection: close\r\n")
    for (header in extraHeaders) head.append(header).append("\r\n")
    head.append("\r\n")
    output.write(head.toString().toByteArray(Charsets.US_ASCII))
    if (body.isNotEmpty()) output.write(body)
    output.flush()
  }

  private fun readHeaders(input: BufferedInputStream): List<String>? {
    val lines = ArrayList<String>()
    val current = ByteArrayOutputStream()
    var total = 0
    while (true) {
      val b = input.read()
      if (b == -1) return if (lines.isEmpty() && current.size() == 0) null else lines + current.toString(Charsets.UTF_8.name())
      total++
      if (total > MAX_HEADER_BYTES || lines.size > MAX_HEADER_LINES) return null
      if (b == '\n'.code) {
        val line = current.toString(Charsets.UTF_8.name()).trimEnd('\r')
        current.reset()
        if (line.isEmpty()) return lines
        lines += line
      } else {
        current.write(b)
      }
    }
  }

  private fun parseQuery(raw: String): Map<String, String> {
    if (raw.isEmpty()) return emptyMap()
    val result = HashMap<String, String>()
    for (pair in raw.split('&')) {
      if (pair.isEmpty()) continue
      val key = pair.substringBefore('=')
      val value = pair.substringAfter('=', "")
      val decodedKey = runCatching { URLDecoder.decode(key, "UTF-8") }.getOrNull() ?: key
      val decodedValue = runCatching { URLDecoder.decode(value, "UTF-8") }.getOrNull() ?: value
      result[decodedKey] = decodedValue
    }
    return result
  }

  companion object {
    private const val BACKLOG = 32
    private const val CLIENT_TIMEOUT_MS = 8_000
    private const val MAX_HEADER_BYTES = 16 * 1024
    private const val MAX_HEADER_LINES = 64

    private fun daemonThreadFactory(prefix: String): ThreadFactory {
      val counter = AtomicInteger(1)
      return ThreadFactory { runnable ->
        Thread(runnable, "$prefix-${counter.getAndIncrement()}").apply { isDaemon = true }
      }
    }
  }
}
