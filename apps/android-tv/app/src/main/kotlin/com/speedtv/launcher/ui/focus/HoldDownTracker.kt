package com.speedtv.launcher.ui.focus

import android.os.SystemClock
import android.view.KeyEvent

enum class HoldDownResult { NONE, OPEN_LIBRARY, CONSUME }

class HoldDownTracker(
  private val thresholdMillis: Long = 450L,
  private val timeSource: () -> Long = SystemClock::uptimeMillis,
) {
  private var armedAt: Long? = null
  private var triggered = false

  fun onKeyEvent(event: KeyEvent, overlayActive: Boolean): HoldDownResult =
    onKeyEvent(event.action, event.keyCode, event.repeatCount, event.eventTime, overlayActive)

  fun onKeyEvent(
    action: Int,
    keyCode: Int,
    repeatCount: Int,
    eventTime: Long = timeSource(),
    overlayActive: Boolean = false,
  ): HoldDownResult {
    if (keyCode != KeyEvent.KEYCODE_DPAD_DOWN || overlayActive) {
      if (action == KeyEvent.ACTION_DOWN && repeatCount == 0) cancel()
      return HoldDownResult.NONE
    }
    if (action == KeyEvent.ACTION_UP) {
      val consume = triggered
      cancel()
      return if (consume) HoldDownResult.CONSUME else HoldDownResult.NONE
    }
    if (action != KeyEvent.ACTION_DOWN) return HoldDownResult.NONE
    if (triggered) return HoldDownResult.CONSUME
    val start = armedAt
    if (start == null) {
      armedAt = eventTime
      return HoldDownResult.NONE
    }
    return if (eventTime - start >= thresholdMillis) {
      armedAt = null
      triggered = true
      HoldDownResult.OPEN_LIBRARY
    } else {
      HoldDownResult.NONE
    }
  }

  fun isArmed(): Boolean = armedAt != null && !triggered

  /**
   * Fires when a single long key-down produces no repeat events (as with some
   * physical TV remotes and `adb shell input keyevent --longpress`).
   */
  fun triggerAfterHold(): HoldDownResult {
    if (!isArmed()) return HoldDownResult.NONE
    armedAt = null
    triggered = true
    return HoldDownResult.OPEN_LIBRARY
  }

  fun cancel() {
    armedAt = null
    triggered = false
  }
}
