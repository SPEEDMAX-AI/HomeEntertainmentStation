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
import com.speedtv.launcher.ui.focus.FocusId
import com.speedtv.launcher.ui.focus.LauncherFocusNavigator
import com.speedtv.launcher.ui.focus.defaultContentFocus
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.receiveAsFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock

class LauncherViewModel(
  private val preferencesStore: LauncherPreferencesStore,
  private val launcherClock: LauncherClock,
  content: LauncherContent = LauncherCatalog.content,
) : ViewModel() {
  private val mutableState = MutableStateFlow(LauncherUiState(content = content))
  val uiState: StateFlow<LauncherUiState> = mutableState.asStateFlow()
  private val effectChannel = Channel<LauncherEffect>(Channel.BUFFERED)
  val effects = effectChannel.receiveAsFlow()
  private val preferenceWrites = Mutex()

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
        enabledWidgetIds = saved?.enabledWidgetIds.orEmpty(),
        isReady = true,
      )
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
      is LauncherAction.NavigateToolbar -> {
        if (state.overlay != LauncherOverlay.None || state.overlayClosing) return
        val target = LauncherFocusNavigator.toolbarTarget(state.focusedId, action.delta)
        mutableState.value = state.copy(
          focusedId = target,
          selectedTab = when (target) {
            FocusId.TabHome -> HomeTab.HOME
            FocusId.TabWatching -> HomeTab.CONTINUE_WATCHING
            else -> state.selectedTab
          },
        )
      }
      is LauncherAction.SelectTab -> {
        if (state.overlay != LauncherOverlay.None || state.overlayClosing) return
        val next = state.copy(
          selectedTab = action.tab,
          focusedId = if (action.moveToContent) {
            if (action.tab == HomeTab.CONTINUE_WATCHING) state.lastWatchingContentFocus else defaultContentFocus(state.copy(selectedTab = action.tab))
          } else if (action.tab == HomeTab.HOME) FocusId.TabHome else FocusId.TabWatching,
        )
        mutableState.value = next
      }
      LauncherAction.OpenAppLibrary -> if (state.overlay == LauncherOverlay.None && !state.overlayClosing) {
        mutableState.value = state.copy(overlay = LauncherOverlay.AppLibrary, focusedId = FocusId.LibraryApp("netflix"))
      }
      LauncherAction.OpenWallpaperPanel -> if (state.overlay == LauncherOverlay.None && !state.overlayClosing) {
        mutableState.value = state.copy(
          overlay = LauncherOverlay.WallpaperPanel(FocusId.ToolbarWallpaper),
          focusedId = FocusId.WallpaperChoice(state.wallpaperId),
        )
      }
      LauncherAction.OpenWidgetPanel -> if (state.overlay == LauncherOverlay.None && !state.overlayClosing) {
        mutableState.value = state.copy(
          overlay = LauncherOverlay.WidgetPanel(FocusId.ToolbarWidgets),
          focusedId = FocusId.WidgetChoice(WidgetId.WEATHER),
        )
      }
      LauncherAction.CloseOverlay -> if (state.overlay != LauncherOverlay.None && !state.overlayClosing) {
        mutableState.value = state.copy(overlayClosing = true)
      }
      is LauncherAction.OverlayExitFinished -> if (state.overlayClosing) {
        mutableState.value = state.copy(overlay = LauncherOverlay.None, overlayClosing = false, focusedId = action.returnFocus)
      }
      is LauncherAction.ChooseWallpaper -> {
        if (state.wallpaperId != action.id) {
          mutableState.value = state.copy(wallpaperId = action.id)
          savePreference { setWallpaper(action.id) }
        }
      }
      is LauncherAction.ToggleWidget -> {
        val updated = if (action.id in state.enabledWidgetIds) {
          state.enabledWidgetIds.filterNot { it == action.id }
        } else {
          state.enabledWidgetIds + action.id
        }
        val lastHome = if (state.lastHomeContentFocus == FocusId.HomeWidget(action.id) && action.id !in updated) {
          FocusId.Input("hdmi1")
        } else state.lastHomeContentFocus
        mutableState.value = state.copy(enabledWidgetIds = updated, lastHomeContentFocus = lastHome)
        savePreference { setEnabledWidgets(updated) }
      }
      is LauncherAction.ActivateApp -> {
        val name = state.content.libraryApps.firstOrNull { it.id == action.id }?.name ?: return
        toast("Opening $name")
      }
      is LauncherAction.ActivateInput -> {
        val input = state.content.inputs.firstOrNull { it.id == action.id } ?: return
        toast("Switching to ${input.name} · ${input.source}")
      }
      is LauncherAction.ActivateMedia -> {
        val media = state.content.continueWatching.firstOrNull { it.id == action.id } ?: return
        toast("Resuming ${media.title}")
      }
      is LauncherAction.ActivateWidget -> toast(widgetMessage(action.id, state))
      LauncherAction.SearchUnavailable -> toast("Search is not available in this mock")
      LauncherAction.SettingsUnavailable -> toast("Settings are not available in this mock")
    }
  }

  private fun onFocusChanged(state: LauncherUiState, id: FocusId) {
    val allowed = when (state.overlay) {
      LauncherOverlay.None -> id !is FocusId.LibraryApp && id !is FocusId.LibraryClose && id !is FocusId.WallpaperChoice && id !is FocusId.WidgetChoice && id != FocusId.PanelClose
      LauncherOverlay.AppLibrary -> id is FocusId.LibraryApp || id == FocusId.LibraryClose
      is LauncherOverlay.WallpaperPanel -> id is FocusId.WallpaperChoice || id == FocusId.PanelClose
      is LauncherOverlay.WidgetPanel -> id is FocusId.WidgetChoice || id == FocusId.PanelClose
    }
    if (!allowed || state.overlayClosing) return
    mutableState.value = state.copy(
      focusedId = id,
      lastHomeContentFocus = if (id is FocusId.Input || id is FocusId.HomeWidget) id else state.lastHomeContentFocus,
      lastWatchingContentFocus = if (id is FocusId.Media) id else state.lastWatchingContentFocus,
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
}
