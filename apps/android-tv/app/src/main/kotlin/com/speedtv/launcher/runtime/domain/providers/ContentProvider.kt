package com.speedtv.launcher.runtime.domain.providers

import com.speedtv.launcher.runtime.domain.AsyncValue
import com.speedtv.launcher.runtime.domain.RuntimeProvider
import com.speedtv.launcher.runtime.domain.model.MediaItem
import kotlinx.coroutines.flow.Flow

interface ContentProvider : RuntimeProvider {
  fun observeContinueWatching(): Flow<AsyncValue<List<MediaItem>>>
}
