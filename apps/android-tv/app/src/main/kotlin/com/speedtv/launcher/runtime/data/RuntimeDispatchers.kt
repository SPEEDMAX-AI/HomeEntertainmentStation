package com.speedtv.launcher.runtime.data

import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers

interface RuntimeDispatchers {
  val io: CoroutineDispatcher
  val default: CoroutineDispatcher
  val main: CoroutineDispatcher

  companion object {
    val Default: RuntimeDispatchers = DefaultRuntimeDispatchers()
  }
}

class DefaultRuntimeDispatchers : RuntimeDispatchers {
  override val io: CoroutineDispatcher = Dispatchers.IO
  override val default: CoroutineDispatcher = Dispatchers.Default
  override val main: CoroutineDispatcher = Dispatchers.Main.immediate
}
