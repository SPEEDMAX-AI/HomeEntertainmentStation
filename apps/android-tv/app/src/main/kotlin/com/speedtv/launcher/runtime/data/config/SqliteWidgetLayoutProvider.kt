package com.speedtv.launcher.runtime.data.config

import com.speedtv.launcher.runtime.domain.AsyncValue
import com.speedtv.launcher.runtime.domain.LayoutWriteResult
import com.speedtv.launcher.runtime.domain.ProviderError
import com.speedtv.launcher.runtime.domain.ProviderErrorReason
import com.speedtv.launcher.runtime.domain.WidgetLayout
import com.speedtv.launcher.runtime.domain.WidgetLayoutCapabilities
import com.speedtv.launcher.runtime.domain.WidgetLayoutProvider
import com.speedtv.launcher.runtime.domain.config.LauncherConfigStore
import com.speedtv.launcher.runtime.domain.model.WidgetId
import com.speedtv.launcher.runtime.domain.toProviderError
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.catch
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.flow.map

class SqliteWidgetLayoutProvider(
  private val store: LauncherConfigStore,
  private val timeSource: () -> Long = System::currentTimeMillis,
) : WidgetLayoutProvider {
  override fun observeLayout(): Flow<AsyncValue<WidgetLayout>> = flow {
    emit(AsyncValue.Loading())
    store.observe().collect { configuration ->
      emit(
        AsyncValue.Success(
          value = WidgetLayout(configuration.orderedWidgetIds, configuration.layoutRevision),
          sourceId = SOURCE_ID,
          updatedAtMs = timeSource(),
        ),
      )
    }
  }.catch { error ->
    emit(AsyncValue.Failure(error.toProviderError()))
  }

  override fun capabilities(): Flow<WidgetLayoutCapabilities> = observeLayout().map { layout ->
    WidgetLayoutCapabilities(canReorder = layout is AsyncValue.Success)
  }.distinctUntilChanged()

  override suspend fun replaceLayout(
    orderedIds: List<WidgetId>,
    expectedRevision: Long?,
  ): LayoutWriteResult = try {
    LayoutWriteResult.Success(store.replaceWidgetLayout(orderedIds, expectedRevision))
  } catch (conflict: LayoutConflict) {
    LayoutWriteResult.Failure(ProviderError(ProviderErrorReason.CONFLICT, "Stored layout revision is ${conflict.actualRevision}"))
  } catch (error: IllegalArgumentException) {
    LayoutWriteResult.Failure(ProviderError(ProviderErrorReason.MALFORMED_DATA, "Widget layout validation failed"))
  } catch (error: Exception) {
    LayoutWriteResult.Failure(error.toProviderError())
  }

  companion object {
    const val SOURCE_ID = "sqlite-widget-layout"
  }
}
