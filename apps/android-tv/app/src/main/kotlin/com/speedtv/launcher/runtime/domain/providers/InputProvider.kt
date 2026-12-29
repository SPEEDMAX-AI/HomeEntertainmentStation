package com.speedtv.launcher.runtime.domain.providers

import com.speedtv.launcher.runtime.domain.ActionResult
import com.speedtv.launcher.runtime.domain.AsyncValue
import com.speedtv.launcher.runtime.domain.ProviderError
import com.speedtv.launcher.runtime.domain.ProviderErrorReason
import com.speedtv.launcher.runtime.domain.RuntimeProvider
import com.speedtv.launcher.runtime.domain.model.InputSource
import kotlinx.coroutines.flow.Flow

interface InputProvider : RuntimeProvider {
  fun observeInputs(): Flow<AsyncValue<List<InputSource>>>
  suspend fun selectInput(id: String): ActionResult
}

internal fun unsupportedInputSelection() = ActionResult.Failure(
  ProviderError(ProviderErrorReason.UNAVAILABLE, "Global TV input switching is not available to this app"),
)
