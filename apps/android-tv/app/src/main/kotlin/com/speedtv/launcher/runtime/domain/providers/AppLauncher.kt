package com.speedtv.launcher.runtime.domain.providers

import com.speedtv.launcher.runtime.domain.ActionResult

interface AppLauncher {
  suspend fun launch(appId: String): ActionResult
}
