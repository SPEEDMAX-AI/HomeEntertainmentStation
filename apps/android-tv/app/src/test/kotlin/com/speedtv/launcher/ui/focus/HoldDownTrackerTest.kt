package com.speedtv.launcher.ui.focus

import android.view.KeyEvent
import org.junit.Assert.assertEquals
import org.junit.Test

class HoldDownTrackerTest {
  private var now = 0L
  private val tracker = HoldDownTracker(timeSource = { now })

  private fun down(at: Long = now, repeat: Int = 0): HoldDownResult = tracker.onKeyEvent(
    action = KeyEvent.ACTION_DOWN,
    keyCode = KeyEvent.KEYCODE_DPAD_DOWN,
    repeatCount = repeat,
    eventTime = at,
  )

  private fun up(at: Long = now): HoldDownResult = tracker.onKeyEvent(
    action = KeyEvent.ACTION_UP,
    keyCode = KeyEvent.KEYCODE_DPAD_DOWN,
    repeatCount = 0,
    eventTime = at,
  )

  @Test
  fun `short press and release never opens the library`() {
    assertEquals(HoldDownResult.NONE, down(at = 1000))
    assertEquals(HoldDownResult.NONE, down(at = 1449, repeat = 1))
    assertEquals(HoldDownResult.NONE, up(at = 1449))
    assertEquals(HoldDownResult.NONE, down(at = 2000))
    assertEquals(HoldDownResult.NONE, up(at = 2001))
  }

  @Test
  fun `450 millisecond hold opens once and consumes the rest of that hold`() {
    assertEquals(HoldDownResult.NONE, down(at = 100))
    assertEquals(HoldDownResult.NONE, down(at = 549, repeat = 1))
    assertEquals(HoldDownResult.OPEN_LIBRARY, down(at = 550, repeat = 2))
    assertEquals(HoldDownResult.CONSUME, down(at = 600, repeat = 3))
    assertEquals(HoldDownResult.CONSUME, up(at = 650))
  }

  @Test
  fun `repeat events do not restart the hold timer`() {
    down(at = 0)
    repeat(4) { index ->
      assertEquals(HoldDownResult.NONE, down(at = (index + 1) * 100L, repeat = index + 1))
    }
    assertEquals(HoldDownResult.OPEN_LIBRARY, down(at = 450, repeat = 5))
  }

  @Test
  fun `early key up and unrelated keys cancel a pending hold`() {
    down(at = 10)
    up(at = 200)
    assertEquals(HoldDownResult.NONE, down(at = 500, repeat = 1))

    tracker.cancel()
    down(at = 1000)
    assertEquals(
      HoldDownResult.NONE,
      tracker.onKeyEvent(
        action = KeyEvent.ACTION_DOWN,
        keyCode = KeyEvent.KEYCODE_DPAD_LEFT,
        repeatCount = 0,
        eventTime = 1100,
      ),
    )
    assertEquals(HoldDownResult.NONE, down(at = 1500, repeat = 1))
  }

  @Test
  fun `explicit cancellation covers lifecycle stop and overlay closing`() {
    down(at = 100)
    tracker.cancel()
    assertEquals(HoldDownResult.NONE, down(at = 600, repeat = 1))
    assertEquals(HoldDownResult.NONE, up(at = 601))
  }

  @Test
  fun `overlay active input cannot trigger a new hold`() {
    assertEquals(
      HoldDownResult.NONE,
      tracker.onKeyEvent(
        action = KeyEvent.ACTION_DOWN,
        keyCode = KeyEvent.KEYCODE_DPAD_DOWN,
        repeatCount = 0,
        eventTime = 100,
        overlayActive = true,
      ),
    )
    assertEquals(
      HoldDownResult.NONE,
      tracker.onKeyEvent(
        action = KeyEvent.ACTION_DOWN,
        keyCode = KeyEvent.KEYCODE_DPAD_DOWN,
        repeatCount = 1,
        eventTime = 600,
        overlayActive = true,
      ),
    )
  }
}
