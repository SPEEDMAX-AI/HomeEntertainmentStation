package com.speedtv.launcher.runtime.data.network

import org.junit.Assert.assertEquals
import org.junit.Test

class WifiSignalTest {
  @Test
  fun `rssi maps to four signal bars`() {
    assertEquals(4, wifiSignalBars(-40))
    assertEquals(4, wifiSignalBars(-55))
    assertEquals(3, wifiSignalBars(-56))
    assertEquals(3, wifiSignalBars(-67))
    assertEquals(2, wifiSignalBars(-68))
    assertEquals(2, wifiSignalBars(-78))
    assertEquals(1, wifiSignalBars(-79))
    assertEquals(1, wifiSignalBars(-95))
    assertEquals(2, wifiSignalBars(null))
  }

  @Test
  fun `disconnected wifi reports zero bars`() {
    assertEquals(0, wifiSignalLevel(false, -40))
    assertEquals(0, wifiSignalLevel(false, null))
    assertEquals(4, wifiSignalLevel(true, -50))
    assertEquals(1, wifiSignalLevel(true, -90))
    assertEquals(2, wifiSignalLevel(true, null))
  }

  @Test
  fun `labels describe connection and signal strength`() {
    assertEquals("Wi-Fi not connected", wifiSignalLabel(false, null))
    assertEquals("Wi-Fi connected", wifiSignalLabel(true, null))
    assertEquals("Wi-Fi connected · signal 3 of 4 · -60 dBm", wifiSignalLabel(true, -60))
  }
}
