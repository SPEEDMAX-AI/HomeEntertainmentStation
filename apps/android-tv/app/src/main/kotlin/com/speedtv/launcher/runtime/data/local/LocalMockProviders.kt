package com.speedtv.launcher.runtime.data.local

import com.speedtv.launcher.data.LauncherCatalog
import com.speedtv.launcher.runtime.domain.ActionResult
import com.speedtv.launcher.runtime.domain.AsyncValue
import com.speedtv.launcher.runtime.domain.LayoutWriteResult
import com.speedtv.launcher.runtime.domain.ProviderDescriptor
import com.speedtv.launcher.runtime.domain.ProviderError
import com.speedtv.launcher.runtime.domain.ProviderErrorReason
import com.speedtv.launcher.runtime.domain.WidgetLayout
import com.speedtv.launcher.runtime.domain.WidgetLayoutCapabilities
import com.speedtv.launcher.runtime.domain.WidgetLayoutProvider
import com.speedtv.launcher.runtime.domain.model.LauncherApp
import com.speedtv.launcher.runtime.domain.model.InputSource
import com.speedtv.launcher.runtime.domain.model.LauncherContent
import com.speedtv.launcher.runtime.domain.model.MediaItem
import com.speedtv.launcher.runtime.domain.model.WidgetData
import com.speedtv.launcher.runtime.domain.model.WidgetId
import com.speedtv.launcher.runtime.domain.providers.AppCatalog
import com.speedtv.launcher.runtime.domain.providers.AppLauncher
import com.speedtv.launcher.runtime.domain.providers.ContentProvider
import com.speedtv.launcher.runtime.domain.providers.InputProvider
import com.speedtv.launcher.runtime.domain.providers.MediaLauncher
import com.speedtv.launcher.runtime.domain.providers.WidgetDataProvider
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock

private const val MOCK_PRIORITY = 1_000

class LocalMockContentProvider(
  private val content: LauncherContent = LauncherCatalog.content,
  private val timeSource: () -> Long = System::currentTimeMillis,
) : ContentProvider {
  override val descriptor = ProviderDescriptor("local-mock-content", MOCK_PRIORITY, "Local mock content", isMock = true)
  override fun observeContinueWatching(): Flow<AsyncValue<List<MediaItem>>> = flow {
    emit(AsyncValue.Success(content.continueWatching, descriptor.id, timeSource()))
  }
}

class LocalMockInputProvider(
  private val content: LauncherContent = LauncherCatalog.content,
  private val timeSource: () -> Long = System::currentTimeMillis,
) : InputProvider {
  override val descriptor = ProviderDescriptor("local-mock-inputs", MOCK_PRIORITY, "Local mock inputs", isMock = true)
  override fun observeInputs(): Flow<AsyncValue<List<InputSource>>> = flow {
    emit(AsyncValue.Success(content.inputs, descriptor.id, timeSource()))
  }
  override suspend fun selectInput(id: String): ActionResult = ActionResult.Success
}

class LocalMockAppCatalog(
  private val content: LauncherContent = LauncherCatalog.content,
  private val timeSource: () -> Long = System::currentTimeMillis,
) : AppCatalog {
  override val descriptor = ProviderDescriptor("local-mock-apps", MOCK_PRIORITY, "Local mock apps", isMock = true)
  override fun observeApps(): Flow<AsyncValue<List<LauncherApp>>> = flow {
    emit(AsyncValue.Success(content.libraryApps, descriptor.id, timeSource()))
  }
}

class LocalMockAppLauncher : AppLauncher {
  override suspend fun launch(appId: String): ActionResult = ActionResult.Success
}

class LocalMockMediaLauncher : MediaLauncher {
  override suspend fun open(media: MediaItem): ActionResult = ActionResult.Success
}

class LocalMockWidgetDataProvider(
  private val content: LauncherContent = LauncherCatalog.content,
  private val timeSource: () -> Long = System::currentTimeMillis,
) : WidgetDataProvider {
  override val descriptor = ProviderDescriptor("local-mock-widgets", MOCK_PRIORITY, "Local mock widgets", isMock = true)
  override val supportedWidgets: Set<WidgetId> = content.widgets.mapTo(linkedSetOf()) { it.id }

  override fun observeWidget(id: WidgetId): Flow<AsyncValue<WidgetData>> = flow {
    val definition = content.widgets.firstOrNull { it.id == id }
    if (definition == null) {
      emit(AsyncValue.Failure(ProviderError(ProviderErrorReason.UNAVAILABLE, "Unsupported widget")))
    } else {
      emit(AsyncValue.Success(WidgetData.Static(id, definition), descriptor.id, timeSource()))
    }
  }
}

class LocalMockWidgetLayoutProvider(
  initialOrderedIds: List<WidgetId> = emptyList(),
  initialRevision: Long = 0L,
  canReorder: Boolean = true,
  private val timeSource: () -> Long = System::currentTimeMillis,
) : WidgetLayoutProvider {
  init {
    require(initialRevision >= 0L) { "Revision must not be negative" }
    require(initialOrderedIds.size <= WidgetId.entries.size) { "Too many widgets" }
    require(initialOrderedIds.distinct().size == initialOrderedIds.size) { "Widget IDs must be distinct" }
  }

  private val writes = Mutex()
  private val layout = MutableStateFlow<AsyncValue<WidgetLayout>>(
    AsyncValue.Success(WidgetLayout(initialOrderedIds, initialRevision), SOURCE_ID, timeSource()),
  )
  private val mutableCapabilities = MutableStateFlow(WidgetLayoutCapabilities(canReorder))

  override fun observeLayout(): Flow<AsyncValue<WidgetLayout>> = layout.asStateFlow()
  override fun capabilities(): Flow<WidgetLayoutCapabilities> = mutableCapabilities.asStateFlow()

  override suspend fun replaceLayout(
    orderedIds: List<WidgetId>,
    expectedRevision: Long?,
  ): LayoutWriteResult = writes.withLock {
    if (!mutableCapabilities.value.canReorder) {
      return@withLock LayoutWriteResult.Failure(ProviderError(ProviderErrorReason.UNAVAILABLE, "Layout is read-only"))
    }
    if (orderedIds.distinct().size != orderedIds.size || orderedIds.size > WidgetId.entries.size) {
      return@withLock LayoutWriteResult.Failure(ProviderError(ProviderErrorReason.MALFORMED_DATA, "Invalid widget layout"))
    }
    val current = (layout.value as AsyncValue.Success).value
    if (expectedRevision != null && expectedRevision != current.revision) {
      return@withLock LayoutWriteResult.Failure(ProviderError(ProviderErrorReason.CONFLICT, "Stored layout revision is ${current.revision}"))
    }
    val updated = WidgetLayout(orderedIds, current.revision + 1L)
    layout.value = AsyncValue.Success(updated, SOURCE_ID, timeSource())
    LayoutWriteResult.Success(updated.revision)
  }

  fun setCanReorder(enabled: Boolean) {
    mutableCapabilities.value = mutableCapabilities.value.copy(canReorder = enabled)
  }

  companion object {
    const val SOURCE_ID = "local-mock-widget-layout"
  }
}
