package com.speedtv.launcher.runtime.domain

enum class CapabilityStatus { AVAILABLE, EMPTY, UNAVAILABLE, PERMISSION_DENIED, TIMEOUT, MALFORMED_DATA, UNKNOWN }

/** Counts/status only: no titles, account names, viewing history, or full app inventory. */
data class CapabilityReport(
  val leanbackSupported: Boolean = false,
  val readTvListingsDeclared: Boolean = false,
  val readTvListingsGranted: Boolean = false,
  val tvProviderAvailable: Boolean = false,
  val watchNextStatus: CapabilityStatus = CapabilityStatus.UNAVAILABLE,
  val watchNextVisibleRowCount: Int? = null,
  val previewStatus: CapabilityStatus = CapabilityStatus.UNAVAILABLE,
  val previewVisibleRowCount: Int? = null,
  val leanbackActivityCount: Int = 0,
  val tvInputCount: Int = 0,
  val tvInputTypes: List<Int> = emptyList(),
  val homeRoleAvailable: Boolean? = null,
  val notificationListenerGranted: Boolean? = null,
)

interface CapabilityDiscovery {
  suspend fun discover(): CapabilityReport
}
