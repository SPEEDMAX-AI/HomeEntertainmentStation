package com.speedtv.launcher.runtime.data.androidtv

import android.content.Context
import android.content.Intent
import android.media.tv.TvInputInfo
import android.media.tv.TvInputManager
import android.os.Build
import android.os.Handler
import android.os.Looper
import com.speedtv.launcher.R
import com.speedtv.launcher.runtime.data.RuntimeDispatchers
import com.speedtv.launcher.runtime.domain.ActionResult
import com.speedtv.launcher.runtime.domain.AsyncValue
import com.speedtv.launcher.runtime.domain.ProviderDescriptor
import com.speedtv.launcher.runtime.domain.ProviderError
import com.speedtv.launcher.runtime.domain.ProviderErrorReason
import com.speedtv.launcher.runtime.domain.model.InputSource
import com.speedtv.launcher.runtime.domain.providers.InputProvider
import com.speedtv.launcher.runtime.domain.toProviderError
import java.util.concurrent.atomic.AtomicLong
import kotlinx.coroutines.channels.awaitClose
import kotlinx.coroutines.flow.callbackFlow
import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.launch
import kotlinx.coroutines.withTimeout

class TvInputManagerInputProvider(
  context: Context,
  private val dispatchers: RuntimeDispatchers = RuntimeDispatchers.Default,
  private val queryTimeoutMs: Long = 2_500L,
  override val descriptor: ProviderDescriptor = ProviderDescriptor("tv-input-manager", 100, "TV inputs"),
  private val timeSource: () -> Long = System::currentTimeMillis,
) : InputProvider {
  private val appContext = context.applicationContext
  private val manager: TvInputManager? = appContext.getSystemService(TvInputManager::class.java)

  override fun observeInputs() = manager?.let { tvInputManager ->
    callbackFlow {
      val generation = AtomicLong()
      fun refresh() {
        val requestGeneration = generation.incrementAndGet()
        launch(dispatchers.io) {
          val result = try {
            withTimeout(queryTimeoutMs) {
              AsyncValue.Success(queryInputs(tvInputManager), descriptor.id, timeSource())
            }
          } catch (error: Exception) {
            if (error is kotlinx.coroutines.CancellationException && error !is kotlinx.coroutines.TimeoutCancellationException) throw error
            AsyncValue.Failure(error.toProviderError())
          }
          if (generation.get() == requestGeneration) trySend(result)
        }
      }
      val callback = object : TvInputManager.TvInputCallback() {
        override fun onInputAdded(inputId: String?) = refresh()
        override fun onInputRemoved(inputId: String?) = refresh()
        override fun onInputUpdated(inputId: String?) = refresh()
        override fun onInputStateChanged(inputId: String?, state: Int) = refresh()
        override fun onTvInputInfoUpdated(inputInfo: TvInputInfo?) = refresh()
      }
      val registered = try {
        tvInputManager.registerCallback(callback, Handler(Looper.getMainLooper()))
        true
      } catch (error: Exception) {
        trySend(AsyncValue.Failure(error.toProviderError()))
        false
      }
      trySend(AsyncValue.Loading())
      refresh()
      awaitClose {
        if (registered) tvInputManager.unregisterCallback(callback)
      }
    }
  } ?: flowOf(AsyncValue.Failure(ProviderError(ProviderErrorReason.UNAVAILABLE, "TvInputManager is unavailable")))

  override suspend fun selectInput(id: String): ActionResult {
    // Android exposes no public API to switch HDMI inputs directly. TCL/Google TV
    // handle the system input picker via com.android.tv.action.VIEW_INPUTS.
    return try {
      val intent = Intent("com.android.tv.action.VIEW_INPUTS")
        .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
      if (intent.resolveActivity(appContext.packageManager) != null) {
        appContext.startActivity(intent)
        ActionResult.Success
      } else {
        ActionResult.Failure(
          ProviderError(ProviderErrorReason.UNAVAILABLE, "Input picker is not available on this TV"),
        )
      }
    } catch (error: Exception) {
      ActionResult.Failure(error.toProviderError())
    }
  }

  private fun queryInputs(manager: TvInputManager): List<InputSource> = manager.tvInputList
    .filterNot { Build.VERSION.SDK_INT >= 24 && it.isHidden(appContext) }
    .mapNotNull { info ->
      try {
        val packageName = info.serviceInfo?.packageName
        val customLabel = if (Build.VERSION.SDK_INT >= 24) info.loadCustomLabel(appContext)?.toString() else null
        val label = info.loadLabel(appContext)?.toString()
        val name = customLabel?.takeIf { it.isNotBlank() } ?: label?.takeIf { it.isNotBlank() } ?: info.id
        val resourceIcon = R.drawable.ic_tv
        InputSource(
          id = info.id,
          name = name,
          source = label ?: if (info.type == TvInputInfo.TYPE_HDMI) "HDMI" else "TV input",
          status = if (info.isPassthroughInput) "Passthrough" else "Available",
          artworkRes = if (info.type == TvInputInfo.TYPE_HDMI) R.drawable.artwork_hdmi_live else R.drawable.artwork_hdmi_game,
          iconRes = resourceIcon,
          iconUri = info.serviceInfo?.takeIf { it.icon != 0 && packageName != null }?.let { "android.resource://$packageName/${it.icon}" },
          packageName = packageName,
          inputType = info.type,
          isPassthrough = info.isPassthroughInput,
        )
      } catch (_: Exception) {
        null
      }
    }
    .sortedBy { it.id }
}
