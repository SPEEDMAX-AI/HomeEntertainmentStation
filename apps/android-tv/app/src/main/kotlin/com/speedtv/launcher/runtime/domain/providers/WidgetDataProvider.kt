package com.speedtv.launcher.runtime.domain.providers

import com.speedtv.launcher.runtime.domain.AsyncValue
import com.speedtv.launcher.runtime.domain.RuntimeProvider
import com.speedtv.launcher.runtime.domain.model.WidgetData
import com.speedtv.launcher.runtime.domain.model.WidgetId
import kotlinx.coroutines.flow.Flow

interface WidgetDataProvider : RuntimeProvider {
  val supportedWidgets: Set<WidgetId>
  fun observeWidget(id: WidgetId): Flow<AsyncValue<WidgetData>>
}
