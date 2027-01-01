package com.speedtv.launcher.runtime.data.watchingapi

import com.speedtv.launcher.runtime.data.trending.TmdbJson
import com.speedtv.launcher.runtime.data.trending.TrendingParseException

/**
 * `/d1/execute` (docs/product/domains/04-device-protocol.md §2.5.8): the hub posts one
 * ActionPlan step and the device reports `{status, error?}`.
 *
 * Only `open_intent` (§2.4.3(2)) is implemented. The hub owns the plan and therefore owns
 * `onFailure`: `id` / `target` / `when` / `timeoutMs` / `onFailure` are accepted and ignored
 * here so the device never nests a second state machine.
 */
data class D1OpenIntent(
  val uri: String,
  val packageName: String?,
  val component: String?,
  val extras: Map<String, D1ExtraValue>,
)

/** JSON scalar an intent extra can carry; arrays/objects are rejected as a malformed step. */
sealed interface D1ExtraValue {
  data class Text(val value: String) : D1ExtraValue
  data class Flag(val value: Boolean) : D1ExtraValue
  data class Number(val value: Double) : D1ExtraValue
}

enum class D1ExecuteStatus(val wire: String) {
  SUCCEEDED("succeeded"),
  FAILED("failed"),
  PENDING("pending"),
}

/**
 * What the device reports for one step. `failed` always carries a stable code —
 * [D1ErrorCode.INTENT_UNRESOLVED] means the target app/activity is not installed, which the hub
 * turns into the item-level failure notice.
 */
data class D1ExecuteResult(
  val status: D1ExecuteStatus,
  val code: String? = null,
  val message: String? = null,
) {
  companion object {
    fun succeeded() = D1ExecuteResult(D1ExecuteStatus.SUCCEEDED)
    fun failed(code: String, message: String) = D1ExecuteResult(D1ExecuteStatus.FAILED, code, message)
  }
}

object D1ErrorCode {
  const val INTENT_UNRESOLVED = "INTENT_UNRESOLVED"
  const val INVALID_INTENT = "INVALID_INTENT"
  const val INVALID_REQUEST = "INVALID_REQUEST"
  const val UNSUPPORTED_OP = "UNSUPPORTED_OP"

  /** Android aborts background activity starts; the launcher needs to be visible or overlay-capable. */
  const val BACKGROUND_BLOCKED = "BACKGROUND_BLOCKED"
  const val EXECUTION_FAILED = "EXECUTION_FAILED"
  const val EXECUTION_UNAVAILABLE = "EXECUTION_UNAVAILABLE"
}

/** Push-to-device step execution; implemented on Android by the intent launcher. */
fun interface D1StepExecutor {
  fun executeOpenIntent(request: D1OpenIntent): D1ExecuteResult
}

/** Raised for a malformed step or an op this device does not implement (HTTP 400). */
class D1RequestException(val code: String, message: String) : Exception(message)

/** Parses and validates the posted step body; throws [D1RequestException] on anything unusable. */
fun parseD1OpenIntent(body: String): D1OpenIntent {
  val root = try {
    TmdbJson.parseObject(body)
  } catch (_: TrendingParseException) {
    throw D1RequestException(D1ErrorCode.INVALID_REQUEST, "Body is not a JSON object")
  } catch (_: Exception) {
    throw D1RequestException(D1ErrorCode.INVALID_REQUEST, "Body is not a JSON object")
  }
  val op = (root["op"] as? String)?.trim().orEmpty()
  if (op.isEmpty()) throw D1RequestException(D1ErrorCode.INVALID_REQUEST, "Step is missing op")
  if (op != "open_intent") {
    throw D1RequestException(D1ErrorCode.UNSUPPORTED_OP, "Only open_intent is supported by this device")
  }
  val params = root["params"] as? Map<*, *>
    ?: throw D1RequestException(D1ErrorCode.INVALID_REQUEST, "open_intent needs a params object")
  val uri = (params["uri"] as? String)?.trim().orEmpty()
  val packageName = (params["package"] as? String)?.trim()?.takeIf { it.isNotEmpty() }
  val component = (params["component"] as? String)?.trim()?.takeIf { it.isNotEmpty() }
  if (uri.isEmpty() && packageName == null) {
    throw D1RequestException(D1ErrorCode.INVALID_REQUEST, "open_intent needs a uri or a package")
  }
  if (component != null && !component.contains('/')) {
    throw D1RequestException(D1ErrorCode.INVALID_REQUEST, "component must be package/class")
  }
  return D1OpenIntent(
    uri = uri,
    packageName = packageName,
    component = component,
    extras = parseExtras(params["extras"]),
  )
}

private fun parseExtras(raw: Any?): Map<String, D1ExtraValue> {
  if (raw == null) return emptyMap()
  val map = raw as? Map<*, *>
    ?: throw D1RequestException(D1ErrorCode.INVALID_REQUEST, "extras must be an object")
  val extras = LinkedHashMap<String, D1ExtraValue>(map.size)
  for ((key, value) in map) {
    val name = (key as? String)?.takeIf { it.isNotEmpty() }
      ?: throw D1RequestException(D1ErrorCode.INVALID_REQUEST, "extras keys must be non-empty strings")
    val parsed = when (value) {
      null -> continue
      is String -> D1ExtraValue.Text(value)
      is Boolean -> D1ExtraValue.Flag(value)
      is Double -> D1ExtraValue.Number(value)
      is Float -> D1ExtraValue.Number(value.toDouble())
      is Number -> D1ExtraValue.Number(value.toDouble())
      else -> throw D1RequestException(
        D1ErrorCode.INVALID_REQUEST,
        "extras values must be strings, numbers or booleans",
      )
    }
    extras[name] = parsed
  }
  return extras
}

fun d1ExecuteJson(result: D1ExecuteResult): String {
  val sb = StringBuilder(96)
  sb.append("{\"status\":").append(jsonString(result.status.wire))
  if (result.status != D1ExecuteStatus.SUCCEEDED) {
    sb.append(",\"error\":{\"code\":").append(jsonString(result.code ?: D1ErrorCode.EXECUTION_FAILED))
    sb.append(",\"message\":").append(jsonString(result.message ?: "Step failed")).append('}')
  }
  return sb.append('}').toString()
}
