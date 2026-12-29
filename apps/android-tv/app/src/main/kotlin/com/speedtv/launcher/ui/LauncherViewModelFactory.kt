package com.speedtv.launcher.ui

import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import com.speedtv.launcher.clock.LauncherClock
import com.speedtv.launcher.data.LauncherContent
import com.speedtv.launcher.data.LauncherCatalog
import com.speedtv.launcher.data.LauncherPreferencesStore

class LauncherViewModelFactory(
  private val preferencesStore: LauncherPreferencesStore,
  private val clock: LauncherClock,
  private val content: LauncherContent = LauncherCatalog.content,
) : ViewModelProvider.Factory {
  @Suppress("UNCHECKED_CAST")
  override fun <T : ViewModel> create(modelClass: Class<T>): T {
    require(modelClass.isAssignableFrom(LauncherViewModel::class.java))
    return LauncherViewModel(preferencesStore, clock, content) as T
  }
}
