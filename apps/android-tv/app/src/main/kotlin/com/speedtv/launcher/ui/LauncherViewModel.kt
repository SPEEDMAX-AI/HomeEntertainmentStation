package com.speedtv.launcher.ui

import android.util.Log
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import com.speedtv.launcher.clock.LauncherClock
import com.speedtv.launcher.data.HomeTab
import com.speedtv.launcher.data.LauncherCatalog
import com.speedtv.launcher.data.LauncherContent
import com.speedtv.launcher.data.LauncherPreferencesStore
import com.speedtv.launcher.data.WallpaperId
import com.speedtv.launcher.data.WidgetId
import com.speedtv.launcher.runtime.domain.ActionResult
import com.speedtv.launcher.runtime.domain.AsyncValue
import com.speedtv.launcher.runtime.domain.LayoutWriteResult
import com.speedtv.launcher.runtime.domain.LauncherRepository
import com.speedtv.launcher.runtime.domain.LauncherSnapshot
import com.speedtv.launcher.runtime.domain.ProviderError
import com.speedtv.launcher.runtime.domain.ProviderErrorReason
import com.speedtv.launcher.runtime.domain.WidgetLayout
import com.speedtv.launcher.runtime.domain.WidgetLayoutCapabilities
import com.speedtv.launcher.runtime.domain.WidgetLayoutProvider
import com.speedtv.launcher.runtime.data.WidgetLayoutWriteCompletion
import com.speedtv.launcher.runtime.data.WidgetLayoutWriteRequest
import com.speedtv.launcher.runtime.data.WidgetLayoutWriter
import com.speedtv.launcher.ui.focus.FocusId
import com.speedtv.launcher.ui.focus.LauncherFocusNavigator
import com.speedtv.launcher.ui.focus.SettingsSection
import com.speedtv.launcher.ui.focus.defaultContentFocus
import com.speedtv.launcher.ui.focus.tabFocusId
import com.speedtv.launcher.ui.focus.toHomeTabOrNull
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.catch
import kotlinx.coroutines.flow.receiveAsFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock

class LauncherViewModel(
  private val preferencesStore: LauncherPreferencesStore,
  private val launcherClock: LauncherClock,
  content: LauncherContent = LauncherCatalog.content,
  private val repository: LauncherRepository? = null,
) : ViewModel() {
  private val mutableState = MutableStateFlow(LauncherUiState(content = content))
  val uiState: StateFlow<LauncherUiState> = mutableState.asStateFlow()
  private val effectChannel = Channel<LauncherEffect>(Channel.BUFFERED)
  val effects = effectChannel.receiveAsFlow()
  private val preferenceWrites = Mutex()
  private var layoutGeneration = 0L
  private var acknowledgedLayoutGeneration = 0L
  private var layoutDirty = false

  private val layoutWriter: WidgetLayoutWriter? = repository?.let { launcherRepository ->
    WidgetLayoutWriter(
      RepositoryWidgetLayoutProvider(launcherRepository),
      viewModelScope,
      onCompletion = ::onLayoutWriteCompletion,
    )
  }

  init {
    viewModelScope.launch {
      val saved = try {
        preferencesStore.read()
      } catch (error: Exception) {
        Log.w("SpeedTV", "Preference load failed", error)
        null
      }
      mutableState.value = mutableState.value.copy(
        wallpaperId = saved?.wallpaperId ?: WallpaperId.SPECTRUM,
        enabledWidgetIds = if (repository == null) saved?.enabledWidgetIds.orEmpty() else mutableState.value.enabledWidgetIds,
        persistedWidgetIds = if (repository == null) saved?.enabledWidgetIds.orEmpty() else mutableState.value.persistedWidgetIds,
        isReady = if (repository == null) true else mutableState.value.isReady,
      )
    }
    if (repository != null) {
      observeWidgetLayout(repository)
      observeSnapshot(repository)
      viewModelScope.launch {
        repository.layoutCapabilities()
          .catch {
            emit(WidgetLayoutCapabilities(canReorder = false))
          }
          .collect { capabilities ->
            mutableState.value = mutableState.value.copy(widgetLayoutCapabilities = capabilities)
          }
      }
    }
    viewModelScope.launch {
      launcherClock.ticks.collect { tick ->
        mutableState.value = mutableState.value.copy(clock = launcherClock.snapshot(tick))
      }
    }
  }

  fun onAction(action: LauncherAction) {
    val state = mutableState.value
    when (action) {
      is LauncherAction.FocusChanged -> onFocusChanged(state, action.id)
      LauncherAction.FocusPanelClose -> {
        if (state.overlay.isPanelOverlay && !state.overlayClosing) {
          mutableState.value = state.copy(focusedId = FocusId.PanelClose)
        }
      }
      is LauncherAction.RequestPanelFocus -> {
        val overlay = state.overlay
        val valid = when (overlay) {
          is LauncherOverlay.WidgetPanel ->
            action.id is FocusId.WidgetChoice || action.id == FocusId.PanelClose
          is LauncherOverlay.SettingsPanel ->
            action.id is FocusId.WidgetChoice ||
              action.id == FocusId.PanelClose ||
              (action.id is FocusId.SettingsTab && overlay.section == SettingsSection.WIDGETS)
          else -> false
        }
        if (valid && !state.overlayClosing) {
          val updatedOverlay = if (action.id is FocusId.SettingsTab && overlay is LauncherOverlay.SettingsPanel) {
            overlay.copy(section = action.id.section)
          } else {
            overlay
          }
          mutableState.value = state.copy(focusedId = action.id, overlay = updatedOverlay)
        }
      }
      is LauncherAction.NavigateToolbar -> {
        if (state.overlay != LauncherOverlay.None || state.overlayClosing) return
        // Moving focus along the toolbar only highlights items; it must NOT switch tabs
        // or trigger tab side effects (IPTV autoplay, Gaming auto-wake/HDMI picker).
        // A tab is opened only when the user presses OK/Center (SelectTab).
        val target = LauncherFocusNavigator.toolbarTarget(state.focusedId, action.delta)
        if (state.focusedId != target) {
          mutableState.value = state.copy(focusedId = target)
        }
      }
      LauncherAction.EnterIptvFullscreen -> {
        if (state.selectedTab == HomeTab.IPTV) mutableState.value = state.copy(iptvFullscreen = true)
      }
      LauncherAction.ExitIptvFullscreen -> {
        if (state.iptvFullscreen) mutableState.value = state.copy(iptvFullscreen = false)
      }
      is LauncherAction.SelectTab -> {
        if (state.overlay != LauncherOverlay.None || state.overlayClosing) return
        val next = state.copy(
          selectedTab = action.tab,
          iptvFullscreen = if (action.tab == HomeTab.IPTV) state.iptvFullscreen else false,
          galleryImmersive = if (action.tab == HomeTab.GALLERY) false else state.galleryImmersive,
          focusedId = if (action.moveToContent) {
            defaultContentFocus(state.copy(selectedTab = action.tab))
          } else {
            action.tab.tabFocusId()
          },
        )
        mutableState.value = next
      }
      LauncherAction.OpenAppLibrary -> if (state.overlay == LauncherOverlay.None && !state.overlayClosing) {
        val initialFocus = state.content.libraryApps.firstOrNull()?.let { FocusId.LibraryApp(it.id) } ?: FocusId.LibraryClose
        mutableState.value = state.copy(overlay = LauncherOverlay.AppLibrary, focusedId = initialFocus)
      }
      LauncherAction.OpenWallpaperPanel -> if (state.overlay == LauncherOverlay.None && !state.overlayClosing) {
        mutableState.value = state.copy(
          overlay = LauncherOverlay.WallpaperPanel(FocusId.ToolbarWallpaper),
          focusedId = FocusId.WallpaperChoice(state.wallpaperId),
        )
      }
      LauncherAction.OpenWidgetPanel -> if (state.overlay == LauncherOverlay.None && !state.overlayClosing) {
        val initialId = state.enabledWidgetIds.firstOrNull()
          ?: state.content.widgets.firstOrNull()?.id
          ?: WidgetId.WEATHER
        mutableState.value = state.copy(
          overlay = LauncherOverlay.WidgetPanel(FocusId.ToolbarWidgets),
          focusedId = FocusId.WidgetChoice(initialId),
        )
      }
      is LauncherAction.OpenSettingsPanel -> if (state.overlay == LauncherOverlay.None && !state.overlayClosing) {
        mutableState.value = state.copy(
          overlay = LauncherOverlay.SettingsPanel(action.section, action.returnFocus),
          focusedId = LauncherFocusNavigator.initialSettingsFocus(state, action.section),
        )
      }
      is LauncherAction.SelectSettingsSection -> {
        val overlay = state.overlay as? LauncherOverlay.SettingsPanel
        if (overlay != null && !state.overlayClosing) {
          mutableState.value = state.copy(
            overlay = overlay.copy(section = action.section),
            focusedId = LauncherFocusNavigator.initialSettingsFocus(state, action.section),
          )
        }
      }
      is LauncherAction.OpenSystemSettings -> Unit // Platform callback is invoked by LauncherScreen.
      is LauncherAction.OpenIntegration -> toast("${action.id.title} · coming soon")
      LauncherAction.OpenSystemSettingsUnavailable -> toast("Settings aren't available on this TV")
      LauncherAction.CloseOverlay -> if (
        state.overlay != LauncherOverlay.None && !state.overlayClosing && state.widgetMove == null
      ) {
        mutableState.value = state.copy(overlayClosing = true)
      }
      is LauncherAction.OverlayExitFinished -> if (state.overlayClosing) {
        mutableState.value = state.copy(overlay = LauncherOverlay.None, overlayClosing = false, focusedId = action.returnFocus)
      }
      is LauncherAction.ChooseWallpaper -> {
        if (!state.isReady) return
        if (state.wallpaperId != action.id) {
          mutableState.value = state.copy(wallpaperId = action.id)
          savePreference { setWallpaper(action.id) }
        }
      }
      is LauncherAction.ToggleWidget -> toggleWidget(state, action.id)
      is LauncherAction.BeginWidgetMove -> beginWidgetMove(state, action)
      is LauncherAction.MoveWidget -> reduceMove(state, action, bypassDebounce = false)
      LauncherAction.DropWidget -> reduceMove(state, action, bypassDebounce = true)
      LauncherAction.CancelWidgetMove -> reduceMove(state, action, bypassDebounce = true)
      LauncherAction.RetryWidgetLayoutSave -> {
        if (repository != null && state.widgetLayoutSave.status == LayoutSaveStatus.ERROR) {
          submitLayout(state.enabledWidgetIds, bypassDebounce = true)
        }
      }
      is LauncherAction.ActivateApp -> activateApp(action.id)
      is LauncherAction.ActivateInput -> activateInput(action.id)
      is LauncherAction.ActivateMedia -> activateMedia(action.id)
      is LauncherAction.ActivateWidget -> toast(widgetMessage(action.id, state))
      LauncherAction.EnterGalleryImmersive -> {
        if (state.selectedTab == HomeTab.GALLERY) mutableState.value = state.copy(galleryImmersive = true)
      }
      LauncherAction.ExitGalleryImmersive -> {
        mutableState.value = state.copy(galleryImmersive = false)
      }
      LauncherAction.OpenSearch -> toast("Search isn't available on this TV")
      LauncherAction.OpenSettings -> toast("Settings aren't available on this TV")
      is LauncherAction.UpdateNetworkStatus -> {
        if (state.networkConnected != action.connected) {
          mutableState.value = state.copy(networkConnected = action.connected)
        }
      }
      is LauncherAction.UpdateWifiStatus -> {
        val level = action.level.coerceIn(0, 4)
        if (state.wifiConnected != action.connected || state.wifiSignalLevel != level || state.wifiRssiDbm != action.rssiDbm) {
          mutableState.value = state.copy(
            wifiConnected = action.connected,
            wifiSignalLevel = level,
            wifiRssiDbm = action.rssiDbm,
          )
        }
      }
      LauncherAction.SearchUnavailable -> toast("Search is not available in this mock")
      LauncherAction.SettingsUnavailable -> toast("Settings are not available in this mock")
    }
  }

  private fun toggleWidget(state: LauncherUiState, id: WidgetId) {
    if (!state.isReady || state.widgetMove != null) return
    if (repository != null && !state.widgetLayoutCapabilities.canReorder) {
      toast("Widget layout is not available")
      return
    }
    val removing = id in state.enabledWidgetIds
    if (!removing && state.enabledWidgetIds.size >= state.widgetLayoutCapabilities.maximumWidgets && repository != null) {
      toast("Widget limit reached")
      return
    }
    val updated = if (removing) {
      state.enabledWidgetIds.filterNot { it == id }
    } else {
      state.enabledWidgetIds + id
    }
    val lastHome = if (state.lastHomeContentFocus == FocusId.HomeWidget(id) && id !in updated) {
      updated.firstOrNull()?.let { FocusId.HomeWidget(it) } ?: FocusId.TabHome
    } else {
      state.lastHomeContentFocus
    }
    mutableState.value = state.copy(enabledWidgetIds = updated, lastHomeContentFocus = lastHome)
    submitLayout(updated, bypassDebounce = true)
  }

  private fun reduceWidgetMove(state: LauncherUiState, action: LauncherAction): LauncherUiState {
    // WidgetMoveReducer is workspace-agnostic apart from its overlay guard. Let
    // the Settings hub's Widgets section reuse it by presenting the legacy
    // WidgetPanel overlay shape during reduction and restoring the real overlay.
    val reducerState = if (state.overlay is LauncherOverlay.SettingsPanel && state.overlay.section == SettingsSection.WIDGETS) {
      state.copy(overlay = LauncherOverlay.WidgetPanel(FocusId.ToolbarWidgets))
    } else {
      state
    }
    val reduced = WidgetMoveReducer.reduce(reducerState, action, pickupGeneration = layoutGeneration)
    return when {
      reducerState === state -> reduced
      reduced === reducerState -> state
      else -> reduced.copy(overlay = state.overlay)
    }
  }

  private fun beginWidgetMove(state: LauncherUiState, action: LauncherAction.BeginWidgetMove) {
    val next = reduceWidgetMove(state, action)
    if (next === state) {
      val focus = state.focusedId as? FocusId.WidgetChoice
      if (state.isWidgetWorkspace && focus?.id == action.id && action.id !in state.enabledWidgetIds) {
        toast("Add this widget to Home to reorder it")
      }
      return
    }
    mutableState.value = next
  }

  private fun reduceMove(state: LauncherUiState, action: LauncherAction, bypassDebounce: Boolean) {
    val next = reduceWidgetMove(state, action)
    if (next === state) return
    mutableState.value = next
    if (action !is LauncherAction.BeginWidgetMove) {
      submitLayout(next.enabledWidgetIds, bypassDebounce)
    }
  }

  private fun submitLayout(orderedIds: List<WidgetId>, bypassDebounce: Boolean) {
    val generation = ++layoutGeneration
    layoutDirty = true
    if (repository == null) {
      saveLegacyLayout(generation, orderedIds)
      return
    }
    mutableState.value = mutableState.value.copy(
      widgetLayoutSave = WidgetLayoutSaveUi(LayoutSaveStatus.SAVING, generation = generation),
    )
    layoutWriter?.submit(
      WidgetLayoutWriteRequest(
        generation = generation,
        orderedIds = orderedIds,
        expectedRevision = mutableState.value.widgetLayoutRevision,
        bypassDebounce = bypassDebounce,
      ),
    )
  }

  private fun saveLegacyLayout(generation: Long, orderedIds: List<WidgetId>) {
    viewModelScope.launch {
      preferenceWrites.withLock {
        try {
          preferencesStore.setEnabledWidgets(orderedIds)
          if (generation == layoutGeneration) {
            acknowledgedLayoutGeneration = generation
            layoutDirty = false
            mutableState.value = mutableState.value.copy(persistedWidgetIds = orderedIds)
          }
        } catch (error: Exception) {
          Log.w("SpeedTV", "Preference write failed", error)
          toast("Could not save · change lasts for this session")
        }
      }
    }
  }

  private fun observeSnapshot(repository: LauncherRepository) {
    viewModelScope.launch {
      repository.observeSnapshot()
        .catch { /* A provider failure is already represented by AsyncValue; keep the last usable UI. */ }
        .collect(::applySnapshot)
    }
  }

  private fun applySnapshot(snapshot: LauncherSnapshot) {
    val current = mutableState.value
    val updatedContent = current.content.copy(
      libraryApps = snapshot.apps.replacingPlaceholder(current.content.libraryApps),
      dockApps = snapshot.apps.replacingPlaceholder(current.content.dockApps).take(6),
      inputs = snapshot.inputs.replacingPlaceholder(current.content.inputs),
      continueWatching = snapshot.continueWatching.replacingPlaceholder(current.content.continueWatching),
      recommendations = snapshot.recommendations.sectionValue(),
    )
    val staleSections = buildSet {
      if (snapshot.apps.showsStaleContent()) add(LauncherContentSection.APPS)
      if (snapshot.inputs.showsStaleContent()) add(LauncherContentSection.INPUTS)
      if (snapshot.continueWatching.showsStaleContent()) add(LauncherContentSection.CONTINUE_WATCHING)
      if (snapshot.recommendations.showsStaleContent()) add(LauncherContentSection.RECOMMENDED)
    }
    val realContinue = snapshot.continueWatching.loadedValue()
    val realRecommended = snapshot.recommendations.loadedValue()
    val watchingReady = current.watchingDataReady || realContinue != null || realRecommended != null
    var updated = current.copy(
      content = updatedContent,
      staleContentSections = staleSections,
      nowPlaying = (snapshot.nowPlaying as? com.speedtv.launcher.runtime.domain.AsyncValue.Success)?.value,
      watchingDataReady = watchingReady,
      watchingContinueWatching = realContinue ?: current.watchingContinueWatching,
      watchingRecommendations = realRecommended ?: current.watchingRecommendations,
    )
    val focus = updated.focusedId
    val invalidContentFocus = when (focus) {
      // Inputs live on the Continue Watching tab; widgets live on Home.
      is FocusId.Input -> updated.selectedTab != HomeTab.CONTINUE_WATCHING ||
        updatedContent.inputs.none { it.id == focus.id }
      is FocusId.Media -> updated.selectedTab != HomeTab.CONTINUE_WATCHING ||
        (updatedContent.continueWatching + updatedContent.recommendations).none { it.id == focus.id }
      is FocusId.HomeWidget -> updated.selectedTab != HomeTab.HOME || focus.id !in updated.enabledWidgetIds
      is FocusId.LibraryApp -> updatedContent.libraryApps.none { it.id == focus.id }
      else -> false
    }
    if (invalidContentFocus) {
      val replacement = when {
        focus is FocusId.LibraryApp && updated.overlay == LauncherOverlay.AppLibrary ->
          updatedContent.libraryApps.firstOrNull()?.let { FocusId.LibraryApp(it.id) } ?: FocusId.LibraryClose
        updated.overlay == LauncherOverlay.None -> defaultContentFocus(updated)
        else -> focus
      }
      updated = updated.copy(focusedId = replacement)
    }
    mutableState.value = updated
  }

  private fun observeWidgetLayout(repository: LauncherRepository) {
    viewModelScope.launch {
      repository.observeWidgetLayout()
        .catch {
          emit(AsyncValue.Failure(ProviderError(ProviderErrorReason.UNKNOWN, "Widget layout observation failed")))
        }
        .collect { value ->
          when (value) {
            is AsyncValue.Success -> {
              onLayoutSnapshot(value.value)
              mutableState.value = mutableState.value.copy(isReady = true)
            }
            is AsyncValue.Failure -> {
              value.previous?.let(::onLayoutSnapshot)
              mutableState.value = mutableState.value.copy(isReady = true)
            }
            is AsyncValue.Loading -> value.previous?.let(::onLayoutSnapshot)
            AsyncValue.NotLoaded -> Unit
          }
        }
    }
  }

  private fun onLayoutSnapshot(layout: WidgetLayout) {
    val current = mutableState.value
    mutableState.value = if (layoutDirty || current.widgetMove != null) {
      current.copy(widgetLayoutRevision = layout.revision)
    } else {
      current.copy(
        enabledWidgetIds = layout.orderedIds,
        persistedWidgetIds = layout.orderedIds,
        widgetLayoutRevision = layout.revision,
      )
    }
  }

  private fun onLayoutWriteCompletion(completion: WidgetLayoutWriteCompletion) {
    val request = completion.request
    when (val result = completion.result) {
      is LayoutWriteResult.Success -> {
        val current = mutableState.value
        val newestAcknowledgement = request.generation >= acknowledgedLayoutGeneration
        if (newestAcknowledgement) acknowledgedLayoutGeneration = request.generation
        val isLatest = request.generation == layoutGeneration
        if (isLatest) layoutDirty = false
        mutableState.value = current.copy(
          persistedWidgetIds = if (newestAcknowledgement) request.orderedIds else current.persistedWidgetIds,
          widgetLayoutRevision = if (newestAcknowledgement) result.newRevision else current.widgetLayoutRevision,
          widgetLayoutSave = if (isLatest) {
            WidgetLayoutSaveUi(LayoutSaveStatus.SAVED, generation = request.generation)
          } else {
            current.widgetLayoutSave
          },
        )
      }
      is LayoutWriteResult.Failure -> {
        if (request.generation == layoutGeneration) {
          mutableState.value = mutableState.value.copy(
            widgetLayoutSave = WidgetLayoutSaveUi(
              status = LayoutSaveStatus.ERROR,
              generation = request.generation,
              error = result.error,
            ),
          )
        }
      }
    }
  }

  private fun activateApp(id: String) {
    val state = mutableState.value
    val app = (state.content.libraryApps + state.content.dockApps).firstOrNull { it.id == id } ?: return
    val repository = repository ?: run {
      toast("Opening ${app.name}")
      return
    }
    viewModelScope.launch {
      when (repository.launchApp(id)) {
        ActionResult.Success -> toast("Opening ${app.name}")
        is ActionResult.Failure -> toast("Could not open ${app.name}")
      }
    }
  }

  private fun activateInput(id: String) {
    val input = mutableState.value.content.inputs.firstOrNull { it.id == id } ?: return
    val repository = repository ?: run {
      toast("Switching to ${input.name} · ${input.source}")
      return
    }
    viewModelScope.launch {
      when (repository.selectInput(id)) {
        ActionResult.Success -> toast("Switching to ${input.name} · ${input.source}")
        is ActionResult.Failure -> toast("${input.name} is unavailable")
      }
    }
  }

  private fun activateMedia(id: String) {
    val state = mutableState.value
    val media = (state.content.continueWatching + state.content.recommendations).firstOrNull { it.id == id } ?: return
    val continuing = state.content.continueWatching.any { it.id == id }
    val successMessage = if (continuing) "Resuming ${media.title}" else "Opening ${media.title}"
    val repository = repository ?: run {
      toast(successMessage)
      return
    }
    viewModelScope.launch {
      when (repository.openMedia(media)) {
        ActionResult.Success -> toast(successMessage)
        is ActionResult.Failure -> toast("Could not open ${media.title}")
      }
    }
  }

  private fun onFocusChanged(state: LauncherUiState, id: FocusId) {
    val allowed = when (val overlay = state.overlay) {
      LauncherOverlay.None -> id !is FocusId.LibraryApp &&
        id !is FocusId.LibraryClose &&
        id !is FocusId.WallpaperChoice &&
        id !is FocusId.WidgetChoice &&
        id !is FocusId.SettingsTab &&
        id !is FocusId.SettingsAction &&
        id !is FocusId.SettingsIntegration &&
        id != FocusId.PanelClose
      LauncherOverlay.AppLibrary -> id is FocusId.LibraryApp || id == FocusId.LibraryClose
      is LauncherOverlay.WallpaperPanel -> id is FocusId.WallpaperChoice || id == FocusId.PanelClose
      is LauncherOverlay.WidgetPanel -> id is FocusId.WidgetChoice || id == FocusId.PanelClose
      is LauncherOverlay.SettingsPanel -> when (overlay.section) {
        SettingsSection.WALLPAPER ->
          id is FocusId.WallpaperChoice || id == FocusId.PanelClose || id is FocusId.SettingsTab
        SettingsSection.WIDGETS ->
          id is FocusId.WidgetChoice || id == FocusId.PanelClose || id is FocusId.SettingsTab
        SettingsSection.HEALTH ->
          id is FocusId.SettingsAction || id == FocusId.PanelClose || id is FocusId.SettingsTab
        SettingsSection.INTEGRATIONS ->
          id is FocusId.SettingsIntegration || id == FocusId.PanelClose || id is FocusId.SettingsTab
      }
    }
    if (!allowed || state.overlayClosing) return
    if (state.widgetMove != null && id != state.widgetMove.originalFocus) return
    // Widgets-workspace focus is authoritative from explicit D-pad actions. When
    // keyed rows move between groups Compose may briefly restore a neighbor;
    // treating that fallback as navigation starts a focus ping-pong loop.
    // Pointer activation and D-pad navigation dispatch RequestPanelFocus.
    if (state.isWidgetWorkspace && state.focusedId != id) return
    if (state.focusedId == id) return
    // Page the horizontal rows in as focus approaches the loaded end. Both
    // media rows grow together around the focused row index so vertical moves
    // (Watch Next <-> Recommended <-> Inputs) always land on a composed card.
    var watchNextLimit = state.watchNextLimit
    var recommendationLimit = state.recommendationLimit
    val rowIndex = when (id) {
      is FocusId.Media -> {
        val watchIndex = state.content.continueWatching.indexOfFirst { it.id == id.id }
        if (watchIndex >= 0) watchIndex else state.content.recommendations.indexOfFirst { it.id == id.id }
      }
      is FocusId.Input -> state.content.inputs.indexOfFirst { it.id == id.id }
      else -> -1
    }
    if (rowIndex >= 0) {
      if (rowIndex >= watchNextLimit - 2) {
        watchNextLimit = maxOf(watchNextLimit + MEDIA_PAGE_SIZE, rowIndex + MEDIA_PAGE_SIZE)
      }
      if (rowIndex >= recommendationLimit - 2) {
        recommendationLimit = maxOf(recommendationLimit + MEDIA_PAGE_SIZE, rowIndex + MEDIA_PAGE_SIZE)
      }
    }
    val settingsOverlay = state.overlay as? LauncherOverlay.SettingsPanel
    val updatedOverlay = if (id is FocusId.SettingsTab && settingsOverlay != null) {
      settingsOverlay.copy(section = id.section)
    } else {
      state.overlay
    }
    mutableState.value = state.copy(
      focusedId = id,
      // Focus alone NEVER changes the active tab. Compose focus search can land on a
      // top tab as a side effect (e.g. after full-screen content finishes loading or
      // loses focus) — previously that silently switched to Home. A tab is activated
      // only by an explicit SelectTab action (OK/Center or tap).
      overlay = updatedOverlay,
      watchNextLimit = watchNextLimit,
      recommendationLimit = recommendationLimit,
      lastHomeContentFocus = if (id is FocusId.HomeWidget) id else state.lastHomeContentFocus,
      lastWatchingContentFocus = if (id is FocusId.Media || id is FocusId.Input) id else state.lastWatchingContentFocus,
    )
  }

  private fun savePreference(write: suspend LauncherPreferencesStore.() -> Unit) {
    viewModelScope.launch {
      preferenceWrites.withLock {
        try {
          preferencesStore.write()
        } catch (error: Exception) {
          Log.w("SpeedTV", "Preference write failed", error)
          toast("Could not save · change lasts for this session")
        }
      }
    }
  }

  private fun toast(message: String) {
    effectChannel.trySend(LauncherEffect.ShowToast(message))
  }

  private fun widgetMessage(id: WidgetId, state: LauncherUiState): String = when (id) {
    WidgetId.WEATHER, WidgetId.MINI_WEATHER -> "Weather · London · 22° · Partly cloudy"
    WidgetId.CALENDAR, WidgetId.MINI_DATE -> state.clock?.let { "${it.weekday}, ${it.shortDate}" } ?: "Current date"
    WidgetId.SECONDS_CLOCK, WidgetId.MINI_CLOCK -> state.clock?.let { "${it.time}:${it.seconds}" } ?: "Current time"
    WidgetId.STOCKS -> "Markets · S&P 500 +0.62% · NASDAQ +1.08%"
    WidgetId.KANJI -> "汉字 · hàn zì · Chinese character"
    WidgetId.GROK -> "Grok is ready for your question"
    WidgetId.HACKER_NEWS -> "Hacker News · Top stories"
    WidgetId.MINI_MUSIC -> "Now playing · Nightcall · Kavinsky"
    WidgetId.PHOTO_GALLERY -> "Photo gallery · 4 photos"
  }

  override fun onCleared() {
    layoutWriter?.cancel()
    super.onCleared()
  }
}

private fun <T> AsyncValue<List<T>>.showsStaleContent(): Boolean = when (this) {
  is AsyncValue.Success -> isStale
  is AsyncValue.Loading -> previous != null
  is AsyncValue.Failure -> previous != null
  AsyncValue.NotLoaded -> false
}

/**
 * Real list once loaded (Success or last-known previous); null when no real data exists yet.
 * The repository falls back to the complete mock section for the UI when real providers are
 * empty/failed (sourceId "local-mock-*"); the Watching API must never expose those mock
 * cards, so a mock-sourced section maps to a real empty list instead of its values.
 */
private fun <T> AsyncValue<List<T>>.loadedValue(): List<T>? = when (this) {
  is AsyncValue.Success -> if (sourceId.startsWith("local-mock")) emptyList() else value
  is AsyncValue.Loading -> previous
  is AsyncValue.Failure -> previous
  AsyncValue.NotLoaded -> null
}

private fun <T> AsyncValue<List<T>>.sectionValue(): List<T> = when (this) {
  is AsyncValue.Success -> value
  is AsyncValue.Loading -> previous.orEmpty()
  is AsyncValue.Failure -> previous.orEmpty()
  AsyncValue.NotLoaded -> emptyList()
}

/**
 * Section content for the UI. A resolved answer replaces the placeholder even when it is empty:
 * "nothing to continue watching yet" is the real state and must not keep showing sample cards.
 * Only a section that is still resolving (or failed with nothing to fall back to) keeps the
 * placeholder that is already on screen.
 */
private fun <T> AsyncValue<List<T>>.replacingPlaceholder(placeholder: List<T>): List<T> = when (this) {
  is AsyncValue.Success -> value
  is AsyncValue.Loading -> previous ?: placeholder
  is AsyncValue.Failure -> previous ?: placeholder
  AsyncValue.NotLoaded -> placeholder
}

private class RepositoryWidgetLayoutProvider(
  private val repository: LauncherRepository,
) : WidgetLayoutProvider {
  override fun observeLayout() = repository.observeWidgetLayout()
  override fun capabilities() = repository.layoutCapabilities()

  override suspend fun replaceLayout(orderedIds: List<WidgetId>, expectedRevision: Long?): LayoutWriteResult = try {
    repository.replaceWidgetLayout(orderedIds, expectedRevision)
  } catch (cancellation: CancellationException) {
    throw cancellation
  } catch (_: Exception) {
    LayoutWriteResult.Failure(ProviderError(ProviderErrorReason.UNKNOWN, "Widget layout write failed"))
  }
}
