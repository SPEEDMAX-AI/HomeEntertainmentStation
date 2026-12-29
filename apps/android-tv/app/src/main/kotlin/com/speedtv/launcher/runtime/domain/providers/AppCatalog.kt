package com.speedtv.launcher.runtime.domain.providers

import com.speedtv.launcher.runtime.domain.AsyncValue
import com.speedtv.launcher.runtime.domain.RuntimeProvider
import com.speedtv.launcher.runtime.domain.model.LauncherApp
import kotlinx.coroutines.flow.Flow

interface AppCatalog : RuntimeProvider {
  fun observeApps(): Flow<AsyncValue<List<LauncherApp>>>
}
