package com.speedtv.launcher.runtime.data.network

/**
 * Maps a Wi-Fi RSSI reading (dBm) to a 0..4 bar count.
 * Thresholds: >= -55 dBm = 4 bars, >= -67 = 3, >= -78 = 2, weaker = 1.
 * Unknown RSSI while connected reports 2 bars (a conservative middle value).
 */
fun wifiSignalBars(rssiDbm: Int?): Int = when {
  rssiDbm == null -> 2
  rssiDbm >= -55 -> 4
  rssiDbm >= -67 -> 3
  rssiDbm >= -78 -> 2
  else -> 1
}

/** 0 bars when Wi-Fi is disconnected, otherwise 1..4 bars from the hardware RSSI. */
fun wifiSignalLevel(connected: Boolean, rssiDbm: Int?): Int =
  if (!connected) 0 else wifiSignalBars(rssiDbm).coerceIn(1, 4)

/** Human label used for accessibility / content description. */
fun wifiSignalLabel(connected: Boolean, rssiDbm: Int?): String = when {
  !connected -> "Wi-Fi not connected"
  rssiDbm == null -> "Wi-Fi connected"
  else -> "Wi-Fi connected · signal ${wifiSignalLevel(true, rssiDbm)} of 4 · $rssiDbm dBm"
}
