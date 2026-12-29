package com.speedtv.launcher.runtime.domain

enum class SourceMode { MOCK_ONLY, SYSTEM_WITH_MOCK_FALLBACK, SYSTEM_ONLY }

/** Immutable local/build configuration. Real adapters require both an opt-in flag and OS capability. */
data class RuntimeFeatureFlags(
  val sourceMode: SourceMode = SourceMode.MOCK_ONLY,
  val enablePackageManagerApps: Boolean = false,
  val enableTvProviderContent: Boolean = false,
  val enableTvProviderRecommendations: Boolean = false,
  val enableTvInputs: Boolean = false,
  val enableMediaSessions: Boolean = false,
  val providerQueryTimeoutMs: Long = 2_500L,
) {
  init {
    require(providerQueryTimeoutMs > 0L) { "Provider timeout must be positive" }
  }

  companion object {
    val MockOnly = RuntimeFeatureFlags()

    /** Production device graph: real Android/Google TV data with local fallback. */
    val DeviceIntegration = RuntimeFeatureFlags(
      sourceMode = SourceMode.SYSTEM_WITH_MOCK_FALLBACK,
      enablePackageManagerApps = true,
      enableTvProviderContent = true,
      enableTvProviderRecommendations = true,
      enableTvInputs = true,
      enableMediaSessions = true,
    )
  }
}
