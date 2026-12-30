package com.speedtv.launcher.ui.insights

import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.compose.LocalLifecycleOwner
import kotlinx.coroutines.CancellationException

/**
 * Remembers and loads [UsageInsights] on [kotlinx.coroutines.Dispatchers.IO].
 *
 * - Starts as `null` (loading) and reloads whenever [refreshKey] changes or the host
 *   lifecycle resumes (e.g. returning from the system Usage Access screen).
 * - While refreshing, the previous snapshot is kept until the new one arrives.
 * - Never throws: unexpected loader failures surface as `hasPermission = false`.
 *
 * Typical use: `val insights by rememberUsageInsights()`; pass the value to
 * [ScreenTimeWidgetCard] / [InsightsUsageContent]. Bump [refreshKey] (e.g. a counter in
 * the parent's state) to force an immediate refresh.
 */
@Composable
fun rememberUsageInsights(refreshKey: Int = 0): State<UsageInsights?> {
  val context = LocalContext.current
  val lifecycleOwner = LocalLifecycleOwner.current
  var resumeSignal by remember { mutableIntStateOf(0) }
  val hasObservedResume = remember { mutableStateOf(false) }

  DisposableEffect(lifecycleOwner) {
    val observer = LifecycleEventObserver { _, event ->
      if (event == Lifecycle.Event.ON_RESUME) {
        // Adding an observer to an already-resumed lifecycle dispatches ON_RESUME
        // immediately; ignore that first one so composition does not load twice.
        if (hasObservedResume.value) resumeSignal++ else hasObservedResume.value = true
      }
    }
    lifecycleOwner.lifecycle.addObserver(observer)
    onDispose { lifecycleOwner.lifecycle.removeObserver(observer) }
  }

  return produceState<UsageInsights?>(
    initialValue = null,
    key1 = context,
    key2 = refreshKey,
    key3 = resumeSignal,
  ) {
    value = try {
      loadUsageInsights(context)
    } catch (cancellation: CancellationException) {
      throw cancellation
    } catch (_: Throwable) {
      UsageInsights.empty(hasPermission = false)
    }
  }
}
