package com.speedtv.launcher.ui.theme

import androidx.compose.ui.unit.dp
import org.junit.Assert.assertEquals
import org.junit.Test

class LauncherDimensTest {
  @Test
  fun `four K equivalent scale doubles every spatial design token`() {
    val reference = LauncherDimens(scale = 1f)
    val fourK = LauncherDimens(scale = 2f)

    assertEquals(144.dp, fourK.appIconBox)
    assertEquals(112.dp, fourK.toolbarButton)
    assertEquals(376.dp, fourK.widgetRow)
    assertEquals(36.dp, fourK.widgetHorizontalGap)
    assertEquals(40.dp, fourK.widgetVerticalGap)
    assertEquals(692.dp, fourK.panelWidth)
    assertEquals(reference.appIconBox * 2, fourK.appIconBox)
    assertEquals(reference.widgetRow * 2, fourK.widgetRow)
    assertEquals(reference.panelWidth * 2, fourK.panelWidth)
    assertEquals(reference.contentSideFraction, fourK.contentSideFraction)
  }

  @Test
  fun `timing and fractional tokens do not depend on canvas scale`() {
    val fourK = LauncherDimens(scale = 2f)
    assertEquals(.04f, fourK.contentSideFraction)
    assertEquals(450L, fourK.holdDownThreshold)
    assertEquals(2200L, fourK.toastDuration)
  }

  @Test
  fun `smaller viewport scales geometry without altering layout proportions`() {
    val compact = LauncherDimens(scale = .5f)
    assertEquals(36.dp, compact.appIconBox)
    assertEquals(28.dp, compact.toolbarButton)
    assertEquals(94.dp, compact.widgetRow)
    assertEquals(9.dp, compact.widgetHorizontalGap)
    assertEquals(10.dp, compact.widgetVerticalGap)
    assertEquals(.04f, compact.contentSideFraction)
  }
}
