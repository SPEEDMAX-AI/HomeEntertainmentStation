package com.speedtv.launcher.runtime.data

import com.speedtv.launcher.runtime.domain.ProviderRegistry
import com.speedtv.launcher.runtime.domain.RuntimeProvider
import com.speedtv.launcher.runtime.domain.providers.AppCatalog
import com.speedtv.launcher.runtime.domain.providers.ContentProvider
import com.speedtv.launcher.runtime.domain.providers.InputProvider
import com.speedtv.launcher.runtime.domain.providers.MediaSessionProvider
import com.speedtv.launcher.runtime.domain.providers.RecommendationProvider
import com.speedtv.launcher.runtime.domain.providers.WidgetDataProvider
import kotlin.reflect.KClass

class DefaultProviderRegistry(
  providers: Iterable<RuntimeProvider>,
) : ProviderRegistry {
  constructor(vararg providers: RuntimeProvider) : this(providers.asList())

  private val ordered = providers.toList().sortedWith(
    compareBy<RuntimeProvider> { it.descriptor.priority }.thenBy { it.descriptor.id },
  )

  init {
    val registrations = mutableSetOf<Pair<String, KClass<*>>>()
    ordered.forEach { provider ->
      provider.capabilities().forEach { capability ->
        require(registrations.add(provider.descriptor.id to capability)) {
          "Duplicate provider registration: ${provider.descriptor.id} for ${capability.simpleName}"
        }
      }
    }
  }

  @Suppress("UNCHECKED_CAST")
  override fun <T : RuntimeProvider> providers(type: KClass<T>): List<T> = ordered
    .filter { type.java.isInstance(it) }
    .map { it as T }

  companion object {
    private val capabilities = listOf(
      ContentProvider::class,
      RecommendationProvider::class,
      InputProvider::class,
      AppCatalog::class,
      MediaSessionProvider::class,
      WidgetDataProvider::class,
    )

    private fun RuntimeProvider.capabilities(): List<KClass<*>> = capabilities.filter { it.java.isInstance(this) }
  }
}
