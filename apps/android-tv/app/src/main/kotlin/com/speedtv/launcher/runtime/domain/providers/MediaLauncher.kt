package com.speedtv.launcher.runtime.domain.providers

import com.speedtv.launcher.runtime.domain.ActionResult
import com.speedtv.launcher.runtime.domain.model.MediaItem

interface MediaLauncher {
  suspend fun open(media: MediaItem): ActionResult
}
