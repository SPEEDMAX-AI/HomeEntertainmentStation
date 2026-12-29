package com.speedtv.launcher.ui

import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import com.speedtv.launcher.clock.LauncherClock
import com.speedtv.launcher.data.LauncherCatalog
import com.speedtv.launcher.data.LauncherContent
import com.speedtv.launcher.data.LauncherPreferencesStore
import com.speedtv.launcher.runtime.data.RuntimeGraph
import com.speedtv.launcher.runtime.domain.LauncherRepository
import com.speedtv.launcher.runtime.domain.WidgetLayoutProvider
import com.speedtv.launcher.runtime.domain.config.LauncherConfigStore

class LauncherViewModelFactory(
  private val preferencesStore: LauncherPreferencesStore,
  private val clock: LauncherClock,
  private val content: LauncherContent = LauncherCatalog.content,
  val repository: LauncherRepository? = null,
  val configStore: LauncherConfigStore? = null,
  val widgetLayoutProvider: WidgetLayoutProvider? = null,
) : ViewModelProvider.Factory {
  constructor(
    graph: RuntimeGraph,
    content: LauncherContent = LauncherCatalog.content,
  ) : this(
    preferencesStore = graph.preferencesStore,
    clock = graph.clock,
    content = content,
    repository = graph.repository,
    configStore = graph.configStore,
    widgetLayoutProvider = graph.widgetLayoutProvider,
  )

  @Suppress("UNCHECKED_CAST")
  override fun <T : ViewModel> create(modelClass: Class<T>): T {
    require(modelClass.isAssignableFrom(LauncherViewModel::class.java))
    // Null repository keeps all v1 fakes/tests on their original compatibility path.
    return LauncherViewModel(preferencesStore, clock, content, repository) as T
  }
}
