package com.speedtv.launcher.runtime.domain

/** Lower priority values win. [isMock] drives whole-section fallback, never item mixing. */
data class ProviderDescriptor(
  val id: String,
  val priority: Int,
  val displayName: String,
  val isMock: Boolean = false,
) {
  init {
    require(id.isNotBlank()) { "Provider id must not be blank" }
    require(displayName.isNotBlank()) { "Provider display name must not be blank" }
  }
}

interface RuntimeProvider {
  val descriptor: ProviderDescriptor
}
