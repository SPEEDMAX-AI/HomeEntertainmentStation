package com.speedtv.launcher.runtime.data

import com.speedtv.launcher.runtime.domain.AsyncValue
import com.speedtv.launcher.runtime.domain.ProviderDescriptor
import com.speedtv.launcher.runtime.domain.providers
import com.speedtv.launcher.runtime.domain.providers.AppCatalog
import com.speedtv.launcher.runtime.domain.providers.ContentProvider
import com.speedtv.launcher.runtime.domain.model.LauncherApp
import com.speedtv.launcher.runtime.domain.model.MediaItem
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.emptyFlow
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class DefaultProviderRegistryTest {
  private open class FakeContentProvider(
    id: String,
    priority: Int,
  ) : ContentProvider {
    override val descriptor = ProviderDescriptor(id, priority, "Content $id")
    override fun observeContinueWatching(): Flow<AsyncValue<List<MediaItem>>> = emptyFlow()
  }

  private class FakeAppCatalog(
    id: String,
    priority: Int,
  ) : AppCatalog {
    override val descriptor = ProviderDescriptor(id, priority, "Apps $id")
    override fun observeApps(): Flow<AsyncValue<List<LauncherApp>>> = emptyFlow()
  }

  private class MultiCapabilityProvider(
    id: String,
    priority: Int,
  ) : ContentProvider, AppCatalog {
    override val descriptor = ProviderDescriptor(id, priority, "Multi $id")
    override fun observeContinueWatching(): Flow<AsyncValue<List<MediaItem>>> = emptyFlow()
    override fun observeApps(): Flow<AsyncValue<List<LauncherApp>>> = emptyFlow()
  }

  @Test
  fun `providers are sorted by priority then stable id across shuffled registration`() {
    val providers = listOf<com.speedtv.launcher.runtime.domain.RuntimeProvider>(
      FakeContentProvider("zeta", 20),
      FakeContentProvider("beta", 10),
      FakeContentProvider("alpha", 10),
      FakeAppCatalog("apps", -5),
      FakeContentProvider("first", -10),
    )
    val expectedContent = listOf("first", "alpha", "beta", "zeta")

    repeat(8) { seed ->
      val registry = DefaultProviderRegistry(providers.shuffled(kotlin.random.Random(seed)))
      assertEquals(expectedContent, registry.providers<ContentProvider>().map { it.descriptor.id })
      assertEquals(listOf("apps"), registry.providers<AppCatalog>().map { it.descriptor.id })
    }
  }

  @Test
  fun `duplicate id within one capability fails at graph construction`() {
    val error = org.junit.Assert.assertThrows(IllegalArgumentException::class.java) {
      DefaultProviderRegistry(
        FakeContentProvider("duplicate", 1),
        FakeContentProvider("duplicate", 2),
      )
    }
    assertTrue(error.message.orEmpty().contains("duplicate"))
    assertTrue(error.message.orEmpty().contains("ContentProvider"))
  }

  @Test
  fun `one multi capability provider is returned for each contract without duplicate rejection`() {
    val provider = MultiCapabilityProvider("shared", 1)
    val registry = DefaultProviderRegistry(provider)

    assertEquals(listOf(provider), registry.providers<ContentProvider>())
    assertEquals(listOf(provider), registry.providers<AppCatalog>())
  }

  @Test
  fun `capability queries do not depend on hash or installation order`() {
    val first = FakeContentProvider("same-priority-b", 4)
    val second = FakeContentProvider("same-priority-a", 4)
    val forward = DefaultProviderRegistry(first, second)
    val reverse = DefaultProviderRegistry(second, first)

    assertEquals(
      forward.providers<ContentProvider>().map { it.descriptor.id },
      reverse.providers<ContentProvider>().map { it.descriptor.id },
    )
    assertEquals(listOf("same-priority-a", "same-priority-b"), forward.providers<ContentProvider>().map { it.descriptor.id })
  }
}
