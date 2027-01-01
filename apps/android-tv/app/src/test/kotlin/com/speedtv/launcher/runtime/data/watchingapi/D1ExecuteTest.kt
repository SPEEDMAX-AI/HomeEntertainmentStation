package com.speedtv.launcher.runtime.data.watchingapi

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** `/d1/execute` step parsing and response shapes (04-device-protocol §2.4.3(2), §2.5.8). */
class D1ExecuteTest {
  private fun requestError(body: String): D1RequestException =
    runCatching { parseD1OpenIntent(body) }.exceptionOrNull() as? D1RequestException
      ?: throw AssertionError("expected D1RequestException for: $body")

  @Test
  fun `parses an open_intent step with uri package component and extras`() {
    val step = """
      {"id":"s1","target":"tv-living-7f3a","op":"open_intent","when":"after:s0","timeoutMs":5000,
       "params":{"uri":"https://www.youtube.com/watch?v=abc123","package":"com.google.android.youtube.tv",
                 "component":null,"extras":{"start_index":3,"autoplay":true,"title":"Matrix"}},
       "onFailure":{"op":"open_intent","params":{"uri":"","package":"com.google.android.youtube.tv"}}}
    """.trimIndent()
    val request = parseD1OpenIntent(step)
    assertEquals("https://www.youtube.com/watch?v=abc123", request.uri)
    assertEquals("com.google.android.youtube.tv", request.packageName)
    assertEquals(null, request.component)
    assertEquals(D1ExtraValue.Number(3.0), request.extras["start_index"])
    assertEquals(D1ExtraValue.Flag(true), request.extras["autoplay"])
    assertEquals(D1ExtraValue.Text("Matrix"), request.extras["title"])
  }

  @Test
  fun `accepts the package only fallback and intent uri forms`() {
    // onFailure fallback: no uri, only the package to open.
    val packageOnly = parseD1OpenIntent("{\"op\":\"open_intent\",\"params\":{\"uri\":\"\",\"package\":\"com.google.android.youtube.tv\"}}")
    assertEquals("", packageOnly.uri)
    assertEquals("com.google.android.youtube.tv", packageOnly.packageName)
    assertTrue(packageOnly.extras.isEmpty())

    // `intent:#Intent;...` forms are passed through untouched.
    val intentUri = "intent:#Intent;action=android.intent.action.VIEW;package=com.netflix.ninja;end"
    val intentStep = parseD1OpenIntent("{\"op\":\"open_intent\",\"params\":{\"uri\":\"$intentUri\",\"component\":\"com.netflix.ninja/.MainActivity\"}}")
    assertEquals(intentUri, intentStep.uri)
    assertEquals("com.netflix.ninja/.MainActivity", intentStep.component)
  }

  @Test
  fun `rejects any op other than open_intent`() {
    listOf("play", "select_input", "launch_steam", "actuate", "wake").forEach { op ->
      val error = requestError("{\"op\":\"$op\",\"params\":{}}")
      assertEquals(D1ErrorCode.UNSUPPORTED_OP, error.code)
    }
  }

  @Test
  fun `rejects malformed steps`() {
    assertEquals(D1ErrorCode.INVALID_REQUEST, requestError("not json").code)
    assertEquals(D1ErrorCode.INVALID_REQUEST, requestError("{\"params\":{}}").code)
    assertEquals(D1ErrorCode.INVALID_REQUEST, requestError("{\"op\":\"open_intent\"}").code)
    assertEquals(
      D1ErrorCode.INVALID_REQUEST,
      requestError("{\"op\":\"open_intent\",\"params\":{\"uri\":\"\",\"package\":\"\"}}").code,
    )
    assertEquals(
      D1ErrorCode.INVALID_REQUEST,
      requestError("{\"op\":\"open_intent\",\"params\":{\"uri\":\"https://x.test\",\"component\":\"not-a-component\"}}").code,
    )
    assertEquals(
      D1ErrorCode.INVALID_REQUEST,
      requestError("{\"op\":\"open_intent\",\"params\":{\"uri\":\"https://x.test\",\"extras\":{\"nested\":{\"a\":1}}}}").code,
    )
  }

  @Test
  fun `execute responses carry status and optional error`() {
    assertEquals("{\"status\":\"succeeded\"}", d1ExecuteJson(D1ExecuteResult.succeeded()))
    val failed = d1ExecuteJson(D1ExecuteResult.failed(D1ErrorCode.INTENT_UNRESOLVED, "No activity matched the intent"))
    assertTrue(failed.contains("\"status\":\"failed\""))
    assertTrue(failed.contains("\"code\":\"INTENT_UNRESOLVED\""))
    assertTrue(failed.contains("\"message\":\"No activity matched the intent\""))
    assertEquals("pending", D1ExecuteStatus.PENDING.wire)
  }
}
