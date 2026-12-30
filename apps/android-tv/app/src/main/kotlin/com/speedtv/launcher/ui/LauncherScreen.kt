package com.speedtv.launcher.ui

import android.content.BroadcastReceiver
import android.content.Intent
import android.content.IntentFilter
import android.net.ConnectivityManager
import android.net.Network
import android.net.NetworkCapabilities
import android.net.wifi.WifiManager
import android.os.Build
import android.view.KeyEvent
import androidx.core.content.ContextCompat
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.focusGroup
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
import androidx.compose.ui.focus.FocusDirection
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.blur
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ColorFilter
import androidx.compose.ui.graphics.ColorMatrix
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalFocusManager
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
import com.speedtv.launcher.runtime.data.network.wifiSignalLevel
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
import com.speedtv.launcher.ui.focus.tabFocusId
import com.speedtv.launcher.ui.home.ContinueWatchingContent
import com.speedtv.launcher.ui.home.HomeContent
import com.speedtv.launcher.ui.overlay.OverlayHost
import com.speedtv.launcher.ui.focus.SettingsSection
import com.speedtv.launcher.ui.tabs.GalleryTab
import com.speedtv.launcher.ui.tabs.GamingTab
import com.speedtv.launcher.ui.tabs.InsightsTab
import com.speedtv.launcher.ui.tabs.IptvTab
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
  onOpenSearch: (() -> Boolean)? = null,
  onOpenSettings: (() -> Boolean)? = null,
  onOpenSystemSettings: ((SystemSettingsTarget) -> Boolean)? = null,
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
  val context = LocalContext.current
  val onAction: (LauncherAction) -> Unit = remember(viewModel, onOpenSearch, onOpenSettings, onOpenSystemSettings) {
    { action ->
      when (action) {
        LauncherAction.OpenSearch -> {
          if (onOpenSearch?.invoke() != true) viewModel.onAction(LauncherAction.SearchUnavailable)
        }
        LauncherAction.OpenSettings -> {
          if (onOpenSettings?.invoke() != true) viewModel.onAction(LauncherAction.SettingsUnavailable)
        }
        is LauncherAction.OpenSystemSettings -> {
          val opened = when (action.target) {
            SystemSettingsTarget.SYSTEM -> onOpenSettings?.invoke() == true
            else -> onOpenSystemSettings?.invoke(action.target) == true
          }
          if (!opened) viewModel.onAction(LauncherAction.OpenSystemSettingsUnavailable)
        }
        else -> viewModel.onAction(action)
      }
    }
  }
  DisposableEffect(context, viewModel) {
    val appContext = context.applicationContext
    val cm = appContext.getSystemService(ConnectivityManager::class.java)
    val wifiManager = appContext.getSystemService(WifiManager::class.java)
    fun currentCaps(): NetworkCapabilities? = runCatching {
      cm?.let { it.getNetworkCapabilities(it.activeNetwork) }
    }.getOrNull()
    fun connected(): Boolean =
      currentCaps()?.hasCapability(NetworkCapabilities.NET_CAPABILITY_INTERNET) == true
    // Real hardware Wi-Fi status: active transport + RSSI from WifiManager (fallback:
    // NetworkCapabilities signal strength), mapped to 0..4 bars.
    fun wifiUpdate(): LauncherAction.UpdateWifiStatus {
      val caps = currentCaps()
      val wifiCaps = caps?.hasTransport(NetworkCapabilities.TRANSPORT_WIFI) == true
      val info = runCatching { wifiManager?.connectionInfo }.getOrNull()
      val enabled = runCatching { wifiManager?.isWifiEnabled == true }.getOrDefault(false)
      val infoConnected = enabled && info != null && info.networkId != -1
      val wifiConnected = wifiCaps || infoConnected
      var rssi = info?.rssi?.takeIf { it in -120..-10 }
      if (rssi == null && wifiConnected && Build.VERSION.SDK_INT >= 29) {
        val capRssi = runCatching { caps?.signalStrength }.getOrNull()
        if (capRssi != null && capRssi in -120..-10) rssi = capRssi
      }
      return LauncherAction.UpdateWifiStatus(wifiConnected, wifiSignalLevel(wifiConnected, rssi), rssi)
    }
    fun publish() {
      viewModel.onAction(LauncherAction.UpdateNetworkStatus(connected()))
      viewModel.onAction(wifiUpdate())
    }
    publish()
    val callback = object : ConnectivityManager.NetworkCallback() {
      override fun onAvailable(network: Network) = publish()
      override fun onLost(network: Network) = publish()
      override fun onCapabilitiesChanged(network: Network, caps: NetworkCapabilities) = publish()
    }
    runCatching { cm?.registerDefaultNetworkCallback(callback) }.onFailure { publish() }
    val wifiReceiver = object : BroadcastReceiver() {
      override fun onReceive(ctx: android.content.Context?, intent: Intent?) {
        viewModel.onAction(wifiUpdate())
      }
    }
    val wifiRegistered = runCatching {
      ContextCompat.registerReceiver(
        appContext,
        wifiReceiver,
        IntentFilter().apply {
          addAction(WifiManager.WIFI_STATE_CHANGED_ACTION)
          addAction(WifiManager.RSSI_CHANGED_ACTION)
          addAction(WifiManager.NETWORK_STATE_CHANGED_ACTION)
        },
        ContextCompat.RECEIVER_NOT_EXPORTED,
      )
    }.isSuccess
    onDispose {
      runCatching { cm?.unregisterNetworkCallback(callback) }
      if (wifiRegistered) runCatching { appContext.unregisterReceiver(wifiReceiver) }
    }
  }
  LauncherContent(
    state = state,
    onAction = onAction,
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
  var widgetPickupTimer by remember { mutableStateOf<Job?>(null) }
  var widgetLongPressTriggered by remember { mutableStateOf(false) }
  var widgetCenterDownTime by remember { mutableStateOf<Long?>(null) }
  LaunchedEffect(state.selectedTab) { android.util.Log.i("SpeedTV", "screen tab=${state.selectedTab}") }
  // True while Compose focus is anywhere inside the toolbar (tabs + right-side buttons).
  // Observed directly on the toolbar's focusGroup so full-screen tab content never relies
  // on a stale boolean to decide who owns D-pad input.
  var toolbarFocused by remember { mutableStateOf(true) }
  // True while Compose focus is inside the active tab's content (focusGroup on the wrapper).
  var contentFocused by remember { mutableStateOf(false) }
  val focusManager = LocalFocusManager.current

  DisposableEffect(lifecycleOwner) {
    val observer = LifecycleEventObserver { _, event ->
      if (event == Lifecycle.Event.ON_STOP) {
        holdTimer?.cancel()
        holdTimer = null
        widgetPickupTimer?.cancel()
        widgetPickupTimer = null
        widgetLongPressTriggered = false
        holdDown.cancel()
        onAction(LauncherAction.CancelWidgetMove)
      }
    }
    lifecycleOwner.lifecycle.addObserver(observer)
    onDispose {
      lifecycleOwner.lifecycle.removeObserver(observer)
      holdTimer?.cancel()
      holdTimer = null
      widgetPickupTimer?.cancel()
      widgetPickupTimer = null
      widgetLongPressTriggered = false
      holdDown.cancel()
    }
  }
  LaunchedEffect(state.overlay, state.overlayClosing) {
    holdTimer?.cancel()
    holdTimer = null
    widgetPickupTimer?.cancel()
    widgetPickupTimer = null
    widgetLongPressTriggered = false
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
      val fullScreenTab = state.selectedTab in LauncherFocusNavigator.fullScreenTabs
      if (fullScreenTab && state.overlay == LauncherOverlay.None) {
        // Full-screen tabs (Gallery/IPTV/Gaming/Insights) own their internal Compose
        // focus. Routing is keyed on whether the TOOLBAR currently has focus:
        //  - toolbar focused: Left/Right use the custom tab navigator, Down/Center are
        //    passed to Compose so it enters the content / clicks the focused button.
        //  - content focused: Left/Right/Down/Center are Compose-native. Up first asks
        //    Compose to move within the content; if nothing focusable is above, focus
        //    deterministically escapes to the selected top tab so content can never trap.
        // Back is always left to the tab's own BackHandler.
        if (isBack) return@onPreviewKeyEvent false
        // Center while content is focused belongs to Compose (channel list, cast, photos,
        // gaming buttons...). Center while the toolbar is focused falls through to the shared
        // Center handler below so the focused toolbar item activates like on Home/Watching.
        if (isCenter && !toolbarFocused) return@onPreviewKeyEvent false
        if (!isCenter) {
          if (direction == LauncherDirection.DOWN && toolbarFocused) return@onPreviewKeyEvent false
          if (!toolbarFocused) {
            if (direction == LauncherDirection.UP) {
              if (event.action == KeyEvent.ACTION_DOWN) {
                holdDown.cancel()
                val moved = focusManager.moveFocus(FocusDirection.Up)
                // If Compose could not move up inside the content, or its move landed in
                // the toolbar focus group (which restores whatever toolbar item was last
                // focused, e.g. Watching), explicitly focus the CURRENTLY SELECTED tab.
                if (!moved || !contentFocused) {
                  val tabId = state.selectedTab.tabFocusId()
                  onAction(LauncherAction.FocusChanged(tabId))
                  focusController.request(tabId)
                }
              }
              return@onPreviewKeyEvent true
            }
            return@onPreviewKeyEvent false
          }
        }
      }
      val movingWidget = state.widgetMove != null && state.isWidgetWorkspace
      if (isBack) {
        holdTimer?.cancel()
        holdTimer = null
        widgetPickupTimer?.cancel()
        widgetPickupTimer = null
        widgetLongPressTriggered = false
        holdDown.cancel()
        if (event.action == KeyEvent.ACTION_UP) {
          when {
            movingWidget -> onAction(LauncherAction.CancelWidgetMove)
            state.selectedTab == HomeTab.GALLERY && state.galleryImmersive && state.overlay == LauncherOverlay.None ->
              onAction(LauncherAction.ExitGalleryImmersive)
            else -> onAction(LauncherAction.CloseOverlay)
          }
        }
        return@onPreviewKeyEvent true
      }
      if (isCenter) {
        holdDown.cancel()
        if (movingWidget) {
          if (event.action == KeyEvent.ACTION_UP) onAction(LauncherAction.DropWidget)
          return@onPreviewKeyEvent true
        }
        if (event.action == KeyEvent.ACTION_DOWN && event.repeatCount == 0) {
          holdTimer?.cancel()
          holdTimer = null
          widgetPickupTimer?.cancel()
          widgetLongPressTriggered = false
          widgetCenterDownTime = event.eventTime
          val choice = state.focusedId as? FocusId.WidgetChoice
          if (state.isWidgetWorkspace &&
            choice != null &&
            choice.id in state.enabledWidgetIds &&
            state.widgetLayoutCapabilities.canReorder &&
            state.widgetLayoutCapabilities.supportsLongCenterPickup
          ) {
            widgetPickupTimer = scope.launch {
              // Slightly before the platform long-press timeout so a held
              // center key that releases around ~400 ms still picks up.
              delay(350L)
              widgetLongPressTriggered = true
              onAction(LauncherAction.BeginWidgetMove(choice.id, WidgetMoveTrigger.LONG_CENTER))
            }
          }
        } else if (event.action == KeyEvent.ACTION_UP) {
          val heldMillis = widgetCenterDownTime?.let { event.eventTime - it } ?: 0L
          widgetCenterDownTime = null
          val wasLongPress = widgetLongPressTriggered || heldMillis >= 350L
          widgetPickupTimer?.cancel()
          widgetPickupTimer = null
          widgetLongPressTriggered = false
          if (wasLongPress) {
            // If the test/remote delivers only down + delayed up (no repeat
            // frames), recognise the hold from event timestamps.
            val choice = state.focusedId as? FocusId.WidgetChoice
            if (state.isWidgetWorkspace &&
              choice != null &&
              choice.id in state.enabledWidgetIds &&
              state.widgetLayoutCapabilities.canReorder &&
              state.widgetLayoutCapabilities.supportsLongCenterPickup &&
              state.widgetMove == null
            ) {
              onAction(LauncherAction.BeginWidgetMove(choice.id, WidgetMoveTrigger.LONG_CENTER))
            }
          } else {
            activationFor(state.focusedId)?.let(onAction)
          }
        }
        return@onPreviewKeyEvent true
      }
      if (direction != null && movingWidget) {
        holdTimer?.cancel()
        holdTimer = null
        holdDown.cancel()
        if (event.action == KeyEvent.ACTION_DOWN) {
          when (direction) {
            LauncherDirection.UP -> onAction(LauncherAction.MoveWidget(-1))
            LauncherDirection.DOWN -> onAction(LauncherAction.MoveWidget(1))
            LauncherDirection.LEFT, LauncherDirection.RIGHT -> Unit
          }
        }
        return@onPreviewKeyEvent true
      }
      if (direction == LauncherDirection.RIGHT &&
        state.isWidgetWorkspace &&
        state.focusedId is FocusId.WidgetChoice
      ) {
        if (event.action == KeyEvent.ACTION_DOWN && event.repeatCount == 0) {
          onAction(
            LauncherAction.BeginWidgetMove(
              state.focusedId.id,
              WidgetMoveTrigger.DPAD_RIGHT,
            ),
          )
        }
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
            val target = LauncherFocusNavigator.nextFocus(state, direction)
            if (target != null) {
              if (state.isWidgetWorkspace) {
                onAction(LauncherAction.RequestPanelFocus(target))
              } else if (target == FocusId.PanelClose) {
                onAction(LauncherAction.FocusPanelClose)
              } else if (target is FocusId.Media && state.overlay == LauncherOverlay.None) {
                // Lazy rows may not have composed the target card yet, so the
                // FocusRequester does not exist. Commit the focus state first:
                // ContinueWatchingContent then pages/scrolls the row, composes
                // the card, and applies real focus on the next frame.
                onAction(LauncherAction.FocusChanged(target))
              }
              focusController.request(target)
            }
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
      LaunchedEffect(state.focusedId, state.widgetMove?.draggedId, state.enabledWidgetIds) {
        val choice = state.focusedId as? FocusId.WidgetChoice
        if (choice != null && state.isWidgetWorkspace && !state.overlayClosing) {
          withFrameNanos { }
          focusController.request(choice)
        }
      }
      Box(Modifier.fillMaxSize()) {
        WallpaperLayer(state.wallpaperId, blurred = state.overlay == LauncherOverlay.AppLibrary)
        val homeEnabled = state.overlay == LauncherOverlay.None && !state.overlayClosing
        CompositionLocalProvider(LocalLauncherInteractionEnabled provides homeEnabled) {
          HomeLayer(
            state = state,
            onAction = onAction,
            modifier = Modifier
              .fillMaxSize()
              // The full-screen grid is an expansion of the Dock: hide the
              // Home content (including its Dock) so only the live wallpaper
              // shows through the translucent grid, never a duplicate Dock.
              .graphicsLayer { alpha = if (state.overlay == LauncherOverlay.AppLibrary) 0f else 1f }
              // Live full-screen blur was too expensive on TV GPUs; the opaque
              // modal scrim provides the visual separation without jank.
              .then(if (!homeEnabled) Modifier.clearAndSetSemantics { } else Modifier),
            onToolbarFocusChanged = { toolbarFocused = it },
            onContentFocusChanged = { contentFocused = it },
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
private fun WallpaperLayer(wallpaperId: WallpaperId, blurred: Boolean = false) {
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
          // Blur only the static wallpaper behind the translucent app grid;
          // Home and animated grid content remain unblurred for TV-GPU speed.
          .then(if (blurred && Build.VERSION.SDK_INT >= 31) Modifier.blur(5.dp * d.scale) else Modifier),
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
  onToolbarFocusChanged: (Boolean) -> Unit = {},
  onContentFocusChanged: (Boolean) -> Unit = {},
) {
  val d = LocalLauncherDimens.current
  BoxWithConstraints(modifier) {
    val side = maxWidth * d.contentSideFraction
    val fullScreenTab = state.selectedTab in LauncherFocusNavigator.fullScreenTabs
    val immersiveGallery = state.selectedTab == HomeTab.GALLERY && state.galleryImmersive
    val immersiveIptv = state.selectedTab == HomeTab.IPTV && state.iptvFullscreen
    val immersive = immersiveGallery || immersiveIptv
    val contentSide = if (immersive) 0.dp else if (fullScreenTab) side * .5f else side
    Column(
      Modifier.fillMaxSize().padding(
        top = if (immersive) 0.dp else d.space6,
        bottom = if (immersive) 0.dp else 12.dp * d.scale,
      ),
    ) {
      if (!immersive) {
        LauncherToolbar(
          selectedTab = state.selectedTab,
          clock = state.clock,
          onAction = onAction,
          modifier = Modifier.fillMaxWidth().padding(horizontal = side),
          nowPlaying = state.nowPlaying,
          networkConnected = state.networkConnected,
          wifiConnected = state.wifiConnected,
          wifiSignalLevel = state.wifiSignalLevel,
          wifiRssiDbm = state.wifiRssiDbm,
          onToolbarFocusChanged = onToolbarFocusChanged,
        )
        Spacer(Modifier.height(d.space6))
      }
      Box(
        Modifier
          .fillMaxWidth()
          .weight(1f)
          .padding(horizontal = contentSide)
          .focusGroup()
          .onFocusChanged { onContentFocusChanged(it.hasFocus) },
      ) {
        when (state.selectedTab) {
          HomeTab.HOME -> HomeContent(
            widgets = state.enabledWidgetIds.mapNotNull { id -> state.content.widgets.firstOrNull { it.id == id } },
            clock = state.clock,
            onAction = onAction,
            modifier = Modifier.fillMaxSize(),
          )
          HomeTab.CONTINUE_WATCHING -> ContinueWatchingContent(
            state.content.continueWatching.take(state.watchNextLimit),
            onAction,
            Modifier.fillMaxSize(),
            recommendations = state.content.recommendations.take(state.recommendationLimit),
            isStale = LauncherContentSection.CONTINUE_WATCHING in state.staleContentSections,
            recommendationsStale = LauncherContentSection.RECOMMENDED in state.staleContentSections,
            focusedId = state.focusedId,
            inputs = state.content.inputs,
            inputsStale = LauncherContentSection.INPUTS in state.staleContentSections,
            watchNextTotal = state.content.continueWatching.size,
            recommendedTotal = state.content.recommendations.size,
          )
          HomeTab.GALLERY -> GalleryTab(
            immersive = state.galleryImmersive,
            onEnterImmersive = { onAction(LauncherAction.EnterGalleryImmersive) },
            onExitImmersive = { onAction(LauncherAction.ExitGalleryImmersive) },
            modifier = Modifier.fillMaxSize(),
          )
          HomeTab.IPTV -> IptvTab(
            onOpenSettings = {
              onAction(LauncherAction.OpenSettingsPanel(SettingsSection.INTEGRATIONS, FocusId.ToolbarSettings))
            },
            modifier = Modifier.fillMaxSize(),
            fullscreen = state.iptvFullscreen,
            onToggleFullscreen = {
              onAction(
                if (state.iptvFullscreen) LauncherAction.ExitIptvFullscreen
                else LauncherAction.EnterIptvFullscreen,
              )
            },
          )
          HomeTab.GAMING -> GamingTab(
            inputs = state.content.inputs,
            onSwitchInput = { id -> onAction(LauncherAction.ActivateInput(id)) },
            onOpenSettings = {
              onAction(LauncherAction.OpenSettingsPanel(SettingsSection.INTEGRATIONS, FocusId.ToolbarSettings))
            },
            modifier = Modifier.fillMaxSize(),
          )
          HomeTab.INSIGHTS -> InsightsTab(Modifier.fillMaxSize())
        }
      }
      // The Dock belongs to Home only; Watching/Gallery/IPTV/Gaming/Insights use
      // the full height of the screen.
      if (state.selectedTab == HomeTab.HOME) {
        Spacer(Modifier.height(d.space4))
        LauncherDock(
          apps = state.content.dockApps,
          expanded = state.dockExpanded,
          onAction = onAction,
          // The Dock uses half the normal content margin so its seven 16:9 tiles
          // are larger and easier to read from the sofa.
          modifier = Modifier.padding(horizontal = side * .5f),
        )
      }
    }
  }
}
