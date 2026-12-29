package com.speedtv.launcher.ui

sealed interface LauncherEffect {
  data class ShowToast(val message: String) : LauncherEffect
}
