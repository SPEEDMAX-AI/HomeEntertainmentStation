package com.speedtv.launcher.ui.overlay

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.EnterTransition
import androidx.compose.animation.ExitTransition
import androidx.compose.animation.core.MutableTransitionState
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.dp
import com.speedtv.launcher.ui.LauncherAction
import com.speedtv.launcher.ui.LauncherContentSection
import com.speedtv.launcher.ui.LauncherOverlay
import com.speedtv.launcher.ui.LauncherUiState
import com.speedtv.launcher.ui.components.rememberReducedMotion
import com.speedtv.launcher.ui.focus.FocusId
import com.speedtv.launcher.ui.library.AppLibraryScreen
import com.speedtv.launcher.ui.settings.SettingsScreen
import com.speedtv.launcher.ui.theme.LocalLauncherDimens

@Composable
fun OverlayHost(
  state: LauncherUiState,
  onAction: (LauncherAction) -> Unit,
  modifier: Modifier = Modifier,
) {
  val d = LocalLauncherDimens.current
  val reducedMotion = rememberReducedMotion()
  val density = LocalDensity.current
  BoxWithConstraints(modifier.fillMaxSize()) {
    when (val overlay = state.overlay) {
      LauncherOverlay.None -> Unit
      LauncherOverlay.AppLibrary -> {
        val transition = remember { MutableTransitionState(false) }
        LaunchedEffect(transition, state.overlayClosing) { transition.targetState = !state.overlayClosing }
        NotifyExitFinished(transition, state.overlayClosing, FocusId.DockLibrary, onAction)
        AnimatedVisibility(
          visibleState = transition,
          modifier = Modifier.fillMaxSize(),
          enter = slideInVertically(tween(if (reducedMotion) 0 else 360)) { it } + fadeIn(tween(if (reducedMotion) 0 else 360)),
          exit = slideOutVertically(tween(if (reducedMotion) 0 else 240)) { it } + fadeOut(tween(if (reducedMotion) 0 else 240)),
        ) {
          AppLibraryScreen(
            state.content.libraryApps,
            onAction,
            isStale = LauncherContentSection.APPS in state.staleContentSections,
          )
        }
      }
      is LauncherOverlay.WallpaperPanel -> {
        val offset = with(density) { (30.dp * d.scale).roundToPx() }
        val backdrop = remember { MutableTransitionState(false) }
        val transition = remember { MutableTransitionState(false) }
        LaunchedEffect(state.overlayClosing) {
          backdrop.targetState = !state.overlayClosing
          transition.targetState = !state.overlayClosing
        }
        NotifyExitFinished(transition, state.overlayClosing, overlay.returnFocus, onAction)
        AnimatedVisibility(backdrop, enter = fadeIn(tween(if (reducedMotion) 0 else 200)), exit = fadeOut(tween(if (reducedMotion) 0 else 220))) {
          ModalBackdrop({ onAction(LauncherAction.CloseOverlay) })
        }
        AnimatedVisibility(
          transition,
          enter = panelEnter(offset, reducedMotion),
          exit = panelExit(offset, reducedMotion),
        ) {
          Box(Modifier.fillMaxSize().padding(top = d.space6, bottom = d.space6, end = maxWidth * d.contentSideFraction)) {
            WallpaperPanel(
              state.content.wallpapers,
              state.wallpaperId,
              onAction,
              Modifier.align(Alignment.CenterEnd).width(d.panelWidth).fillMaxHeight(),
            )
          }
        }
      }
      is LauncherOverlay.WidgetPanel -> {
        val offset = with(density) { (30.dp * d.scale).roundToPx() }
        val backdrop = remember { MutableTransitionState(false) }
        val transition = remember { MutableTransitionState(false) }
        LaunchedEffect(state.overlayClosing) {
          backdrop.targetState = !state.overlayClosing
          transition.targetState = !state.overlayClosing
        }
        NotifyExitFinished(transition, state.overlayClosing, overlay.returnFocus, onAction)
        AnimatedVisibility(backdrop, enter = fadeIn(tween(if (reducedMotion) 0 else 200)), exit = fadeOut(tween(if (reducedMotion) 0 else 220))) {
          ModalBackdrop({ onAction(LauncherAction.CloseOverlay) })
        }
        AnimatedVisibility(transition, enter = panelEnter(offset, reducedMotion), exit = panelExit(offset, reducedMotion)) {
          Box(Modifier.fillMaxSize().padding(top = d.space6, bottom = d.space6, end = maxWidth * d.contentSideFraction)) {
            WidgetPanel(
              state.content.widgets,
              state.enabledWidgetIds,
              onAction,
              Modifier.align(Alignment.CenterEnd).width(d.panelWidth).fillMaxHeight(),
              capabilities = state.widgetLayoutCapabilities,
              move = state.widgetMove,
              layoutSave = state.widgetLayoutSave,
            )
          }
        }
      }
      is LauncherOverlay.SettingsPanel -> {
        val offset = with(density) { (30.dp * d.scale).roundToPx() }
        val backdrop = remember { MutableTransitionState(false) }
        val transition = remember { MutableTransitionState(false) }
        LaunchedEffect(state.overlayClosing) {
          backdrop.targetState = !state.overlayClosing
          transition.targetState = !state.overlayClosing
        }
        NotifyExitFinished(transition, state.overlayClosing, overlay.returnFocus, onAction)
        AnimatedVisibility(backdrop, enter = fadeIn(tween(if (reducedMotion) 0 else 200)), exit = fadeOut(tween(if (reducedMotion) 0 else 220))) {
          ModalBackdrop({ onAction(LauncherAction.CloseOverlay) })
        }
        AnimatedVisibility(transition, enter = panelEnter(offset, reducedMotion), exit = panelExit(offset, reducedMotion)) {
          Box(Modifier.fillMaxSize().padding(top = d.space6, bottom = d.space6, end = maxWidth * d.contentSideFraction)) {
            SettingsScreen(
              state = state,
              section = overlay.section,
              onAction = onAction,
              modifier = Modifier.align(Alignment.CenterEnd).width(d.panelWidth * 1.55f).fillMaxHeight(),
            )
          }
        }
      }
    }
  }
}

private fun panelEnter(offset: Int, reducedMotion: Boolean): EnterTransition =
  slideInHorizontally(tween(if (reducedMotion) 0 else 220)) { offset } + fadeIn(tween(if (reducedMotion) 0 else 220))

private fun panelExit(offset: Int, reducedMotion: Boolean): ExitTransition =
  slideOutHorizontally(tween(if (reducedMotion) 0 else 220)) { offset } + fadeOut(tween(if (reducedMotion) 0 else 220))

@Composable
private fun NotifyExitFinished(
  transition: MutableTransitionState<Boolean>,
  closing: Boolean,
  returnFocus: FocusId,
  onAction: (LauncherAction) -> Unit,
) {
  LaunchedEffect(transition.currentState, transition.isIdle, closing) {
    if (closing && !transition.currentState && transition.isIdle) {
      onAction(LauncherAction.OverlayExitFinished(returnFocus))
    }
  }
}
