package com.speedtv.launcher

import android.accessibilityservice.AccessibilityService
import android.content.Intent
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.util.Log
import android.view.accessibility.AccessibilityEvent

/**
 * Non-destructive Home override for Google TV / TCL firmware that ignores the
 * preferred HOME activity (same approach as CleanMyTV's KeyService stock redirect
 * and Projectivy's override).
 *
 * When the stock Google TV launcher's home window appears, Speed TV brings itself
 * back to the front with short delayed retries (the stock launcher sometimes
 * restarts its home window behind us). No system package is disabled or hidden;
 * turning this accessibility service off restores the stock Home immediately.
 * The service requests window-state events only and never reads screen content.
 */
class HomeRedirectService : AccessibilityService() {
  private val handler = Handler(Looper.getMainLooper())
  private var homeClasses: Set<String> = emptySet()
  private var assistantUntil = 0L
  private var suppressUntil = 0L

  private val redirect = Runnable { bringHome() }
  private val retryDelays = longArrayOf(250L, 1_200L, 5_300L)

  override fun onServiceConnected() {
    super.onServiceConnected()
    @Suppress("DEPRECATION")
    homeClasses = packageManager.queryIntentActivities(
      Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_HOME),
      0,
    ).map { it.activityInfo }
      .filter { it.packageName == STOCK_LAUNCHER }
      .map { it.name }
      .toSet()
    Log.i(TAG, "Home redirect service connected; stock home classes=$homeClasses")
  }

  override fun onAccessibilityEvent(event: AccessibilityEvent?) {
    if (event?.eventType != AccessibilityEvent.TYPE_WINDOW_STATE_CHANGED) return
    val pkg = event.packageName?.toString() ?: return
    val cls = event.className?.toString().orEmpty()
    val now = SystemClock.elapsedRealtime()
    when {
      pkg == ASSISTANT -> {
        // Keep Assistant/Gemini result screens that open inside Google TV's home.
        assistantUntil = now + 30_000L
        cancel()
      }
      pkg == STOCK_LAUNCHER -> {
        // Only the stock launcher's home activity triggers a redirect; its other
        // windows (e.g. overlays/panels) neither trigger nor cancel one.
        if (homeClasses.isEmpty() || cls in homeClasses) {
          if (now < assistantUntil) {
            assistantUntil = 0L
            suppressUntil = now + 2_000L
            cancel()
          } else if (now >= suppressUntil) {
            Log.i(TAG, "Stock home appeared ($cls); redirecting to Speed TV")
            scheduleRedirect()
          }
        }
      }
      pkg == packageName -> Unit // our own Home window does not cancel pending retries
      else -> {
        assistantUntil = 0L
        if (handler.hasCallbacks(redirect)) Log.i(TAG, "Another app appeared ($pkg); redirect cancelled")
        cancel()
      }
    }
  }

  private fun scheduleRedirect() {
    cancel()
    retryDelays.forEach { delay -> handler.postDelayed(redirect, delay) }
  }

  private fun cancel() {
    handler.removeCallbacks(redirect)
  }

  private fun bringHome() {
    Log.i(TAG, "Bringing Speed TV back to front")
    runCatching {
      startActivity(
        Intent(this, MainActivity::class.java).addFlags(
          Intent.FLAG_ACTIVITY_NEW_TASK or
            Intent.FLAG_ACTIVITY_REORDER_TO_FRONT or
            Intent.FLAG_ACTIVITY_SINGLE_TOP,
        ),
      )
    }.onFailure { Log.w(TAG, "Home redirect failed: $it") }
  }

  override fun onInterrupt() {
    cancel()
  }

  override fun onDestroy() {
    cancel()
    super.onDestroy()
  }

  private companion object {
    const val TAG = "SpeedTV"
    const val STOCK_LAUNCHER = "com.google.android.apps.tv.launcherx"
    const val ASSISTANT = "com.google.android.katniss"
  }
}
