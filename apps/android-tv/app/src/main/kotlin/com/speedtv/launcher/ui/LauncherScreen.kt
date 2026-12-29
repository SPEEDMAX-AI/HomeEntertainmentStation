package com.speedtv.launcher.ui

import android.os.Build
import android.view.KeyEvent
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.blur
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ColorFilter
import androidx.compose.ui.graphics.ColorMatrix
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.unit.dp
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.speedtv.launcher.data.HomeTab
import com.speedtv.launcher.data.WallpaperId
import com.speedtv.launcher.ui.components.ContentShell
import com.speedtv.launcher.ui.components.LauncherToast
import com.speedtv.launcher.ui.components.LauncherToastHost
import com.speedtv.launcher.ui.dock.LauncherDock
import com.speedtv.launcher.ui.focus.FocusId
import com.speedtv.launcher.ui.focus.HoldDownResult
import com.speedtv.launcher.ui.focus.HoldDownTracker
import com.speedtv.launcher.ui.focus.LauncherDirection
import com.speedtv.launcher.ui.focus.LauncherFocusController
import com.speedtv.launcher.ui.focus.LauncherFocusNavigator
import com.speedtv.launcher.ui.focus.LocalLauncherFocusController
import com.speedtv.launcher.ui.focus.LocalLauncherFocusedId
import com.speedtv.launcher.ui.focus.LocalLauncherInteractionEnabled
import com.speedtv.launcher.ui.focus.activationFor
import com.speedtv.launcher.ui.home.ContinueWatchingContent
import com.speedtv.launcher.ui.home.HomeContent
import com.speedtv.launcher.ui.overlay.OverlayHost
import com.speedtv.launcher.ui.theme.Graphite
import com.speedtv.launcher.ui.theme.LocalLauncherDimens
import com.speedtv.launcher.ui.theme.WallpaperScrim
import com.speedtv.launcher.ui.toolbar.LauncherToolbar
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

@Composable
fun LauncherScreen(
  viewModel: LauncherViewModel,
  modifier: Modifier = Modifier,
) {
  val state by viewModel.uiState.collectAsStateWithLifecycle()
  var toast by remember { mutableStateOf<LauncherToast?>(null) }
  var generation by remember { mutableIntStateOf(0) }
  LaunchedEffect(viewModel) {
    viewModel.effects.collect { effect ->
      when (effect) {
        is LauncherEffect.ShowToast -> {
          generation += 1
          toast = LauncherToast(generation, effect.message)
        }
      }
    }
  }
  LauncherContent(
    state = state,
    onAction = viewModel::onAction,
    modifier = modifier,
    toast = toast,
    onToastDismiss = { toast = null },
  )
}

@Composable
internal fun LauncherContent(
  state: LauncherUiState,
  onAction: (LauncherAction) -> Unit,
  modifier: Modifier = Modifier,
  toast: LauncherToast? = null,
  onToastDismiss: () -> Unit = {},
) {
  val focusController = remember { LauncherFocusController() }
  val holdDown = remember { HoldDownTracker() }
  val lifecycleOwner = LocalLifecycleOwner.current
  val scope = rememberCoroutineScope()
  var holdTimer by remember { mutableStateOf<Job?>(null) }

  DisposableEffect(lifecycleOwner) {
    val observer = LifecycleEventObserver { _, event ->
      if (event == Lifecycle.Event.ON_STOP) {
        holdTimer?.cancel()
        holdTimer = null
        holdDown.cancel()
      }
    }
    lifecycleOwner.lifecycle.addObserver(observer)
    onDispose {
      lifecycleOwner.lifecycle.removeObserver(observer)
      holdTimer?.cancel()
      holdTimer = null
      holdDown.cancel()
    }
  }
  LaunchedEffect(state.overlay, state.overlayClosing) {
    holdTimer?.cancel()
    holdTimer = null
    holdDown.cancel()
  }

  if (!state.isReady) {
    Box(modifier.fillMaxSize().background(Graphite).testTag("tv_root"))
    return
  }

  val rootModifier = modifier
    .fillMaxSize()
    .background(Graphite)
    .testTag("tv_root")
    .onPreviewKeyEvent { composeEvent ->
      val event = composeEvent.nativeKeyEvent
      val direction = when (event.keyCode) {
        KeyEvent.KEYCODE_DPAD_LEFT -> LauncherDirection.LEFT
        KeyEvent.KEYCODE_DPAD_RIGHT -> LauncherDirection.RIGHT
        KeyEvent.KEYCODE_DPAD_UP -> LauncherDirection.UP
        KeyEvent.KEYCODE_DPAD_DOWN -> LauncherDirection.DOWN
        else -> null
      }
      val isBack = event.keyCode == KeyEvent.KEYCODE_BACK || event.keyCode == KeyEvent.KEYCODE_ESCAPE
      val isCenter = event.keyCode == KeyEvent.KEYCODE_DPAD_CENTER || event.keyCode == KeyEvent.KEYCODE_ENTER || event.keyCode == KeyEvent.KEYCODE_NUMPAD_ENTER
      if (state.overlayClosing && (direction != null || isBack || isCenter)) {
        return@onPreviewKeyEvent true
      }
      if (isBack) {
        holdTimer?.cancel()
        holdTimer = null
        holdDown.cancel()
        if (event.action == KeyEvent.ACTION_UP) onAction(LauncherAction.CloseOverlay)
        return@onPreviewKeyEvent true
      }
      if (isCenter) {
        holdTimer?.cancel()
        holdTimer = null
        holdDown.cancel()
        if (event.action == KeyEvent.ACTION_UP) activationFor(state.focusedId)?.let(onAction)
        return@onPreviewKeyEvent true
      }
      if (direction != null) {
        if (direction == LauncherDirection.DOWN && state.overlay == LauncherOverlay.None) {
          when (holdDown.onKeyEvent(event, overlayActive = false)) {
            HoldDownResult.OPEN_LIBRARY -> {
              holdTimer?.cancel()
              holdTimer = null
              onAction(LauncherAction.OpenAppLibrary)
              return@onPreviewKeyEvent true
            }
            HoldDownResult.CONSUME -> return@onPreviewKeyEvent true
            HoldDownResult.NONE -> Unit
          }
          if (event.action == KeyEvent.ACTION_DOWN && event.repeatCount == 0 && holdDown.isArmed()) {
            holdTimer?.cancel()
            holdTimer = scope.launch {
              // Fallback for remotes/adb long-press that emit no repeat events.
              // Slightly earlier than the repeat threshold so the key-up at
              // ~400 ms cannot cancel the gesture first.
              delay(350L)
              if (holdDown.triggerAfterHold() == HoldDownResult.OPEN_LIBRARY) {
                onAction(LauncherAction.OpenAppLibrary)
              }
            }
          } else if (event.action == KeyEvent.ACTION_UP) {
            holdTimer?.cancel()
            holdTimer = null
          }
        } else if (direction != LauncherDirection.DOWN) {
          holdTimer?.cancel()
          holdTimer = null
          holdDown.cancel()
        } else if (event.action == KeyEvent.ACTION_UP) {
          holdTimer?.cancel()
          holdTimer = null
        }
        if (event.action == KeyEvent.ACTION_DOWN) {
          if (state.focusedId in LauncherFocusNavigator.toolbarOrder &&
            (direction == LauncherDirection.LEFT || direction == LauncherDirection.RIGHT)
          ) {
            onAction(LauncherAction.NavigateToolbar(if (direction == LauncherDirection.LEFT) -1 else 1))
          } else {
            LauncherFocusNavigator.nextFocus(state, direction)?.let(focusController::request)
          }
        }
        return@onPreviewKeyEvent true
      }
      if (event.action == KeyEvent.ACTION_DOWN) holdDown.cancel()
      false
    }

  ContentShell(rootModifier) {
    val d = LocalLauncherDimens.current
    CompositionLocalProvider(
      LocalLauncherFocusController provides focusController,
      LocalLauncherFocusedId provides state.focusedId,
    ) {
      LaunchedEffect(state.focusedId, state.overlay, state.overlayClosing) {
        if (!state.overlayClosing) {
          withFrameNanos { }
          focusController.request(state.focusedId)
        }
      }
      Box(Modifier.fillMaxSize()) {
        WallpaperLayer(state.wallpaperId)
        val homeEnabled = state.overlay == LauncherOverlay.None && !state.overlayClosing
        val hasRightPanel = state.overlay is LauncherOverlay.WallpaperPanel || state.overlay is LauncherOverlay.WidgetPanel
        CompositionLocalProvider(LocalLauncherInteractionEnabled provides homeEnabled) {
          HomeLayer(
            state = state,
            onAction = onAction,
            modifier = Modifier
              .fillMaxSize()
              .then(if (hasRightPanel && Build.VERSION.SDK_INT >= 31) Modifier.blur(7.dp * d.scale) else Modifier)
              .then(if (!homeEnabled) Modifier.clearAndSetSemantics { } else Modifier),
          )
        }
        CompositionLocalProvider(LocalLauncherInteractionEnabled provides !state.overlayClosing) {
          OverlayHost(state, onAction)
        }
        LauncherToastHost(toast, onToastDismiss)
      }
    }
  }
}

private val WallpaperBrightness = ColorFilter.colorMatrix(
  ColorMatrix().apply { setToScale(.78f, .78f, .78f, 1f) },
)

@Composable
private fun WallpaperLayer(wallpaperId: WallpaperId) {
  val d = LocalLauncherDimens.current
  val wallpaper = LauncherCatalogWallpaper(wallpaperId)
  Box(Modifier.fillMaxSize().background(Graphite)) {
    wallpaper?.let {
      Image(
        painter = painterResource(it),
        contentDescription = null,
        modifier = Modifier
          .fillMaxSize()
          .graphicsLayer { scaleX = 1.015f; scaleY = 1.015f }
          .alpha(.96f)
          .then(if (Build.VERSION.SDK_INT >= 31) Modifier.blur(2.dp * d.scale) else Modifier),
        contentScale = ContentScale.Crop,
        colorFilter = WallpaperBrightness,
      )
      Box(Modifier.fillMaxSize().background(WallpaperScrim))
    }
  }
}

@Composable
private fun LauncherCatalogWallpaper(id: WallpaperId): Int? =
  com.speedtv.launcher.data.LauncherCatalog.wallpapers.first { it.id == id }.backgroundRes

@Composable
private fun HomeLayer(
  state: LauncherUiState,
  onAction: (LauncherAction) -> Unit,
  modifier: Modifier = Modifier,
) {
  val d = LocalLauncherDimens.current
  BoxWithConstraints(modifier) {
    val side = maxWidth * d.contentSideFraction
    Column(Modifier.fillMaxSize().padding(top = d.space6, bottom = 18.dp * d.scale)) {
      LauncherToolbar(state.selectedTab, state.clock, onAction, Modifier.fillMaxWidth().padding(horizontal = side))
      Spacer(Modifier.height(d.space6))
      Box(Modifier.fillMaxWidth().weight(1f).padding(horizontal = side)) {
        when (state.selectedTab) {
          HomeTab.HOME -> HomeContent(
            inputs = state.content.inputs,
            widgets = state.enabledWidgetIds.mapNotNull { id -> state.content.widgets.firstOrNull { it.id == id } },
            clock = state.clock,
            onAction = onAction,
            modifier = Modifier.fillMaxSize(),
          )
          HomeTab.CONTINUE_WATCHING -> ContinueWatchingContent(
            state.content.continueWatching,
            onAction,
            Modifier.fillMaxSize(),
          )
        }
      }
      Spacer(Modifier.height(d.space4))
      LauncherDock(
        apps = state.content.dockApps,
        expanded = state.dockExpanded,
        onAction = onAction,
        modifier = Modifier.padding(horizontal = side),
      )
    }
  }
}
