package com.speedtv.launcher.runtime.domain

import kotlin.reflect.KClass

interface ProviderRegistry {
  fun <T : RuntimeProvider> providers(type: KClass<T>): List<T>
}

inline fun <reified T : RuntimeProvider> ProviderRegistry.providers(): List<T> = providers(T::class)
