package com.speedtv.launcher.runtime.domain

import com.speedtv.launcher.runtime.domain.model.WidgetId
import kotlinx.coroutines.flow.Flow

data class WidgetLayout(
  val orderedIds: List<WidgetId>,
  val revision: Long,
)

data class WidgetLayoutCapabilities(
  val canReorder: Boolean,
  val supportsDpadRightPickup: Boolean = true,
  val supportsLongCenterPickup: Boolean = true,
  val maximumWidgets: Int = WidgetId.entries.size,
)

sealed interface LayoutWriteResult {
  data class Success(val newRevision: Long) : LayoutWriteResult
  data class Failure(val error: ProviderError) : LayoutWriteResult
}

interface WidgetLayoutProvider {
  fun observeLayout(): Flow<AsyncValue<WidgetLayout>>
  fun capabilities(): Flow<WidgetLayoutCapabilities>
  suspend fun replaceLayout(
    orderedIds: List<WidgetId>,
    expectedRevision: Long?,
  ): LayoutWriteResult
}
