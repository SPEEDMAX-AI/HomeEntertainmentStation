package com.speedtv.launcher

import java.util.concurrent.atomic.AtomicInteger

/**
 * Whether one of this app's activities is on screen right now. Android blocks background
 * activity starts (BAL) unless the caller is visible or holds "Display over other apps"; the
 * `/d1/execute` handler reads this to report a truthful failure instead of a start that the
 * system silently aborted.
 */
internal object AppVisibility {
  private val resumedActivities = AtomicInteger(0)

  val hasResumedActivity: Boolean
    get() = resumedActivities.get() > 0

  fun onActivityResumed() {
    resumedActivities.incrementAndGet()
  }

  fun onActivityPaused() {
    resumedActivities.updateAndGet { count -> if (count > 0) count - 1 else 0 }
  }
}
