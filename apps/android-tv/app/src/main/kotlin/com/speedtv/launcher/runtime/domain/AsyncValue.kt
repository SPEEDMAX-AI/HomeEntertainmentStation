package com.speedtv.launcher.runtime.domain

sealed interface AsyncValue<out T> {
  data object NotLoaded : AsyncValue<Nothing>
  data class Loading<T>(val previous: T? = null) : AsyncValue<T>
  data class Success<T>(
    val value: T,
    val sourceId: String,
    val updatedAtMs: Long,
    val isStale: Boolean = false,
  ) : AsyncValue<T>
  data class Failure<T>(val error: ProviderError, val previous: T? = null) : AsyncValue<T>
}

enum class ProviderErrorReason {
  UNAVAILABLE,
  PERMISSION_DENIED,
  TIMEOUT,
  OFFLINE,
  EMPTY,
  CONFLICT,
  MALFORMED_DATA,
  UNKNOWN,
}

data class ProviderError(
  val reason: ProviderErrorReason,
  val diagnostic: String? = null,
) {
  companion object {
    val UNAVAILABLE = ProviderErrorReason.UNAVAILABLE
    val PERMISSION_DENIED = ProviderErrorReason.PERMISSION_DENIED
    val TIMEOUT = ProviderErrorReason.TIMEOUT
    val OFFLINE = ProviderErrorReason.OFFLINE
    val EMPTY = ProviderErrorReason.EMPTY
    val CONFLICT = ProviderErrorReason.CONFLICT
    val MALFORMED_DATA = ProviderErrorReason.MALFORMED_DATA
    val UNKNOWN = ProviderErrorReason.UNKNOWN

    fun unavailable(diagnostic: String? = null) = ProviderError(ProviderErrorReason.UNAVAILABLE, diagnostic)
    fun permissionDenied(diagnostic: String? = null) = ProviderError(ProviderErrorReason.PERMISSION_DENIED, diagnostic)
  }
}

sealed interface ActionResult {
  data object Success : ActionResult
  data class Failure(val error: ProviderError) : ActionResult
}

internal fun Throwable.toProviderError(default: ProviderErrorReason = ProviderErrorReason.UNKNOWN): ProviderError = when (this) {
  is SecurityException -> ProviderError(ProviderErrorReason.PERMISSION_DENIED, "Platform permission was denied")
  is kotlinx.coroutines.TimeoutCancellationException -> ProviderError(ProviderErrorReason.TIMEOUT, "Provider query timed out")
  else -> ProviderError(default, "Provider operation failed")
}
