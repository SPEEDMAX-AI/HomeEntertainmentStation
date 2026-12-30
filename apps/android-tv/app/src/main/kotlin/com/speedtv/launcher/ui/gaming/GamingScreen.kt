package com.speedtv.launcher.ui.gaming

import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.focusGroup
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsFocusedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.TransformOrigin
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.disabled
import androidx.compose.ui.semantics.paneTitle
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.tooling.preview.Preview
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.speedtv.launcher.ui.components.ContentShell
import com.speedtv.launcher.ui.theme.FocusIvory
import com.speedtv.launcher.ui.theme.LauncherTextStyles
import com.speedtv.launcher.ui.theme.LibraryBlack
import com.speedtv.launcher.ui.theme.LocalLauncherDimens
import com.speedtv.launcher.ui.theme.Outline
import com.speedtv.launcher.ui.theme.RaisedSurface
import com.speedtv.launcher.ui.theme.SpeedRed
import com.speedtv.launcher.ui.theme.SpeedTvTheme
import com.speedtv.launcher.ui.theme.TextInverse
import com.speedtv.launcher.ui.theme.TextMuted
import com.speedtv.launcher.ui.theme.TextPrimary
import com.speedtv.launcher.ui.theme.TextSecondary
import com.speedtv.launcher.ui.theme.WidgetSurface

/**
 * Presentational state for the Gaming / Steam Deck screen. The parent owns the real state machine
 * and coroutines; this model is only what the UI needs to render copy, buttons, and progress.
 *
 * [mac], [ip], and [hdmiDestination] are display values (already formatted for humans). All have
 * defaults so callers can construct any state with just the fields they know about.
 */
sealed interface GamingUiState {
  val mac: String?
  val ip: String?
  val hdmiDestination: String?

  /** Missing MAC and/or HDMI destination; the screen points the user at Settings. */
  data class NotConfigured(
    val missingMac: Boolean = true,
    val missingHdmi: Boolean = true,
    override val mac: String? = null,
    override val ip: String? = null,
    override val hdmiDestination: String? = null,
  ) : GamingUiState

  /** Configured but not answering probes: Deck is asleep or powered off. "Wake & Play" is enabled. */
  data class Sleeping(
    override val mac: String? = null,
    override val ip: String? = null,
    override val hdmiDestination: String? = null,
  ) : GamingUiState

  /** Magic packet sent; parent is waiting for the Deck to come online. Shows progress. */
  data class Waking(
    override val mac: String? = null,
    override val ip: String? = null,
    override val hdmiDestination: String? = null,
    val message: String? = null,
  ) : GamingUiState

  /** Deck answered a reachability probe; switch to the HDMI input to play. */
  data class Online(
    override val mac: String? = null,
    override val ip: String? = null,
    override val hdmiDestination: String? = null,
  ) : GamingUiState

  /** Wake could not be sent or the Deck never came online. [message] is shown with WoL guidance. */
  data class Error(
    val message: String,
    override val mac: String? = null,
    override val ip: String? = null,
    override val hdmiDestination: String? = null,
  ) : GamingUiState
}

private const val WOL_GUIDANCE =
  "Make sure Steam Deck is in Sleep with Ethernet dock connected and Wake-on-LAN enabled."

private val OnlineGreen = Color(0xFF7ED9A0)
private val BackdropTop = Color(0xFF101B24)
private val BackdropMid = Color(0xFF0A1015)

/**
 * Steam-style status card for the Steam Deck. Purely presentational: [onWake], [onSwitchToHdmi],
 * and [onOpenSettings] just report intent. The parent performs Wake-on-LAN, polling, and the
 * actual TvInputManager HDMI switch, then feeds a new [GamingUiState] back in.
 */
@Composable
fun GamingScreen(
  state: GamingUiState,
  onWake: () -> Unit,
  onSwitchToHdmi: () -> Unit,
  onOpenSettings: () -> Unit,
  modifier: Modifier = Modifier,
) {
  val d = LocalLauncherDimens.current
  val visual = statusVisual(state)
  val configured = state !is GamingUiState.NotConfigured
  val waking = state is GamingUiState.Waking
  val canWake = configured && !waking
  val showSettings = state is GamingUiState.NotConfigured || state is GamingUiState.Error
  val canSwitchHdmi = when (state) {
    is GamingUiState.NotConfigured -> !state.missingHdmi
    else -> true
  }

  val primaryFocus = remember { FocusRequester() }
  val hdmiFocus = remember { FocusRequester() }
  val settingsFocus = remember { FocusRequester() }
  // Remember the entry focus target so later state changes (Waking -> Online) never yank focus
  // away from whichever button the user has navigated to.
  val initialFocus = remember {
    when {
      state is GamingUiState.NotConfigured -> settingsFocus
      configured -> primaryFocus
      else -> hdmiFocus
    }
  }
  LaunchedEffect(Unit) {
    withFrameNanos { }
    runCatching { initialFocus.requestFocus() }
  }

  BoxWithConstraints(
    modifier
      .fillMaxSize()
      .background(Brush.verticalGradient(listOf(BackdropTop, BackdropMid, LibraryBlack)))
      .focusGroup()
      .semantics { paneTitle = "Gaming" }
      .testTag("gaming_screen"),
  ) {
    val side = maxWidth * d.contentSideFraction
    Column(Modifier.fillMaxSize().padding(horizontal = side, vertical = d.space6)) {
      Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
        Text("GAMING", style = LauncherTextStyles.metadata, color = TextSecondary)
        Spacer(Modifier.width(d.space3))
        Box(Modifier.size(6.dp * d.scale).clip(CircleShape).background(SpeedRed))
        Spacer(Modifier.width(d.space3))
        Text("STEAM DECK · WAKE ON LAN", style = LauncherTextStyles.metadata, color = TextMuted)
        Spacer(Modifier.weight(1f))
        Text("ETHERNET DOCK · HDMI INPUT", style = LauncherTextStyles.metadata, color = TextMuted)
      }
      Spacer(Modifier.height(d.space5))
      Row(
        Modifier.fillMaxWidth().weight(1f),
        horizontalArrangement = Arrangement.spacedBy(d.space6),
      ) {
        StatusCard(
          state = state,
          visual = visual,
          configured = configured,
          waking = waking,
          canWake = canWake,
          canSwitchHdmi = canSwitchHdmi,
          showSettings = showSettings,
          onWake = onWake,
          onSwitchToHdmi = onSwitchToHdmi,
          onOpenSettings = onOpenSettings,
          primaryFocus = primaryFocus,
          hdmiFocus = hdmiFocus,
          settingsFocus = settingsFocus,
          modifier = Modifier.weight(1.55f).fillMaxHeight(),
        )
        DetailsPanel(
          state = state,
          modifier = Modifier.weight(1f).fillMaxHeight(),
        )
      }
    }
  }
}

// -----------------------------------------------------------------------------------------------
// Status copy
// -----------------------------------------------------------------------------------------------

private data class StatusVisual(
  val label: String,
  val accent: Color,
  val message: String,
  val hint: String? = null,
)

private fun statusVisual(state: GamingUiState): StatusVisual = when (state) {
  is GamingUiState.NotConfigured -> {
    val missing = buildList {
      if (state.missingMac) add("MAC address")
      if (state.missingHdmi) add("HDMI input")
    }
    StatusVisual(
      label = "NOT CONFIGURED",
      accent = TextSecondary,
      message = if (missing.isEmpty()) {
        "Review the Steam Deck MAC address and HDMI input in Settings to enable wake and play."
      } else {
        "Add ${missing.joinToString(" and ")} in Settings to enable Wake-on-LAN and HDMI switching for your Steam Deck."
      },
      hint = "Open Settings to finish the Gaming setup.",
    )
  }

  is GamingUiState.Sleeping -> StatusVisual(
    label = "SLEEPING / OFFLINE",
    accent = TextMuted,
    message = "Steam Deck is not responding right now. Send a Wake-on-LAN magic packet over the Ethernet dock, then switch the TV to its HDMI input.",
    hint = "Wake-on-LAN requires Sleep mode with the Ethernet dock connected.",
  )

  is GamingUiState.Waking -> StatusVisual(
    label = "WAKING",
    accent = SpeedRed,
    message = state.message ?: "Magic packet sent. Waiting for Steam Deck to come online…",
    hint = "This usually takes 15–45 seconds.",
  )

  is GamingUiState.Online -> StatusVisual(
    label = "ONLINE",
    accent = OnlineGreen,
    message = "Steam Deck is online. Switch the TV to its HDMI input and grab a controller.",
    hint = null,
  )

  is GamingUiState.Error -> StatusVisual(
    label = "WAKE FAILED",
    accent = SpeedRed,
    message = state.message,
    hint = WOL_GUIDANCE,
  )
}

// -----------------------------------------------------------------------------------------------
// Status card (left)
// -----------------------------------------------------------------------------------------------

@Composable
private fun StatusCard(
  state: GamingUiState,
  visual: StatusVisual,
  configured: Boolean,
  waking: Boolean,
  canWake: Boolean,
  canSwitchHdmi: Boolean,
  showSettings: Boolean,
  onWake: () -> Unit,
  onSwitchToHdmi: () -> Unit,
  onOpenSettings: () -> Unit,
  primaryFocus: FocusRequester,
  hdmiFocus: FocusRequester,
  settingsFocus: FocusRequester,
  modifier: Modifier = Modifier,
) {
  val d = LocalLauncherDimens.current
  val shape = RoundedCornerShape(d.mediaRadius)
  Column(
    modifier
      .clip(shape)
      .background(Brush.verticalGradient(listOf(RaisedSurface, WidgetSurface)))
      .border(1.dp * d.scale, Outline.copy(alpha = .7f), shape)
      .padding(horizontal = d.space6, vertical = d.space6),
  ) {
    Row(verticalAlignment = Alignment.CenterVertically) {
      Box(Modifier.size(10.dp * d.scale).clip(CircleShape).background(SpeedRed))
      Spacer(Modifier.width(d.space2))
      Text("VALVE · HANDHELD PC", style = LauncherTextStyles.metadata, color = TextMuted)
    }
    Spacer(Modifier.height(d.space3))
    Text(
      "STEAM DECK",
      style = LauncherTextStyles.libraryTitle.copy(
        fontSize = 62.sp,
        lineHeight = 66.sp,
        letterSpacing = 1.sp,
        fontWeight = FontWeight.ExtraBold,
      ),
      color = TextPrimary,
      maxLines = 1,
      overflow = TextOverflow.Ellipsis,
    )
    Spacer(Modifier.height(d.space3))
    Row(verticalAlignment = Alignment.CenterVertically) {
      StatusDot(accent = visual.accent, pulsing = waking)
      Spacer(Modifier.width(d.space2))
      Text(
        visual.label,
        style = LauncherTextStyles.mediaTitle.copy(fontSize = 24.sp, lineHeight = 28.sp),
        color = TextPrimary,
        maxLines = 1,
        overflow = TextOverflow.Ellipsis,
      )
    }
    Spacer(Modifier.height(d.space3))
    Text(
      visual.message,
      style = LauncherTextStyles.body.copy(fontSize = 18.sp, lineHeight = 25.sp),
      color = TextSecondary,
      maxLines = 3,
      overflow = TextOverflow.Ellipsis,
    )
    if (visual.hint != null) {
      Spacer(Modifier.height(d.space2))
      Row(verticalAlignment = Alignment.Top) {
        Box(
          Modifier
            .padding(top = 5.dp * d.scale)
            .width(3.dp * d.scale)
            .height(14.dp * d.scale)
            .background(visual.accent),
        )
        Spacer(Modifier.width(d.space2))
        Text(
          visual.hint,
          style = LauncherTextStyles.body.copy(fontSize = 14.sp, lineHeight = 19.sp),
          color = TextMuted,
          maxLines = 2,
          overflow = TextOverflow.Ellipsis,
        )
      }
    }
    Spacer(Modifier.weight(1f))
    if (waking) {
      WakeProgressBar()
      Spacer(Modifier.height(d.space5))
    }
    Row(
      horizontalArrangement = Arrangement.spacedBy(d.space3),
      verticalAlignment = Alignment.CenterVertically,
    ) {
      GamingButton(
        text = "Wake & Play",
        onClick = onWake,
        // While waking the button stays focusable (so TV focus is not dropped) but ignores
        // activation and reports itself as disabled to accessibility services.
        enabled = canWake,
        focusable = configured,
        primary = true,
        showProgress = waking,
        focusRequester = primaryFocus,
        modifier = Modifier.testTag("gaming_wake"),
      )
      GamingButton(
        text = "Open HDMI input",
        onClick = onSwitchToHdmi,
        enabled = canSwitchHdmi,
        focusable = canSwitchHdmi,
        trailing = state.hdmiDestination,
        focusRequester = hdmiFocus,
        modifier = Modifier.testTag("gaming_hdmi"),
      )
      if (showSettings) {
        GamingButton(
          text = "Open Settings",
          onClick = onOpenSettings,
          focusRequester = settingsFocus,
          modifier = Modifier.testTag("gaming_settings"),
        )
      }
    }
  }
}

@Composable
private fun StatusDot(accent: Color, pulsing: Boolean, modifier: Modifier = Modifier) {
  val d = LocalLauncherDimens.current
  val alpha = if (pulsing) {
    val transition = rememberInfiniteTransition(label = "statusDot")
    val value by transition.animateFloat(
      initialValue = 1f,
      targetValue = .3f,
      animationSpec = infiniteRepeatable(
        animation = tween(durationMillis = 650, easing = LinearEasing),
        repeatMode = RepeatMode.Reverse,
      ),
      label = "statusDotAlpha",
    )
    value
  } else {
    1f
  }
  Box(modifier.size(12.dp * d.scale).clip(CircleShape).background(accent.copy(alpha = alpha)))
}

@Composable
private fun WakeProgressBar(modifier: Modifier = Modifier) {
  val d = LocalLauncherDimens.current
  val transition = rememberInfiniteTransition(label = "wakeBar")
  val fraction by transition.animateFloat(
    initialValue = 0f,
    targetValue = 1f,
    animationSpec = infiniteRepeatable(
      animation = tween(durationMillis = 1300, easing = LinearEasing),
      repeatMode = RepeatMode.Restart,
    ),
    label = "wakeBarFraction",
  )
  val trackShape = RoundedCornerShape(3.dp * d.scale)
  BoxWithConstraints(
    modifier
      .fillMaxWidth()
      .height(5.dp * d.scale)
      .clip(trackShape)
      .background(Outline.copy(alpha = .45f)),
  ) {
    val segmentWidth = maxWidth * .34f
    val x = (maxWidth + segmentWidth) * fraction - segmentWidth
    Box(
      Modifier
        .offset(x = x)
        .width(segmentWidth)
        .fillMaxHeight()
        .clip(trackShape)
        .background(SpeedRed),
    )
  }
}

@Composable
private fun WakeDots(color: Color) {
  val d = LocalLauncherDimens.current
  val transition = rememberInfiniteTransition(label = "wakeDots")
  Row(
    horizontalArrangement = Arrangement.spacedBy(3.dp * d.scale),
    verticalAlignment = Alignment.CenterVertically,
  ) {
    repeat(3) { index ->
      val alpha by transition.animateFloat(
        initialValue = .25f,
        targetValue = 1f,
        animationSpec = infiniteRepeatable(
          animation = tween(durationMillis = 420, delayMillis = index * 140, easing = LinearEasing),
          repeatMode = RepeatMode.Reverse,
        ),
        label = "wakeDot$index",
      )
      Box(Modifier.size(5.dp * d.scale).clip(CircleShape).background(color.copy(alpha = alpha)))
    }
  }
}

// -----------------------------------------------------------------------------------------------
// Focusable button rows (self-contained; no shared FocusId / launcherFocus dependency)
// -----------------------------------------------------------------------------------------------

@Composable
private fun GamingButton(
  text: String,
  onClick: () -> Unit,
  modifier: Modifier = Modifier,
  enabled: Boolean = true,
  focusable: Boolean = enabled,
  primary: Boolean = false,
  showProgress: Boolean = false,
  trailing: String? = null,
  focusRequester: FocusRequester? = null,
) {
  val d = LocalLauncherDimens.current
  val shape = RoundedCornerShape(d.controlRadius)
  val interaction = remember { MutableInteractionSource() }
  val focused by interaction.collectIsFocusedAsState()
  val scale by animateFloatAsState(
    targetValue = if (focused && focusable) 1.035f else 1f,
    animationSpec = tween(durationMillis = 120),
    label = "gamingButtonScale",
  )
  val background = when {
    !focusable -> RaisedSurface.copy(alpha = .55f)
    focused -> FocusIvory
    primary -> SpeedRed
    else -> RaisedSurface
  }
  val contentColor = when {
    !focusable -> TextMuted.copy(alpha = .75f)
    focused -> TextInverse
    primary && enabled -> TextPrimary
    primary -> TextMuted
    else -> TextPrimary
  }
  val borderColor = when {
    focused && enabled -> FocusIvory
    focusable -> Outline
    else -> Outline.copy(alpha = .5f)
  }
  val trailingLabel = trailing?.trim()?.takeIf { it.isNotEmpty() }?.uppercase()

  Row(
    modifier
      .graphicsLayer {
        scaleX = scale
        scaleY = scale
        // Grow from the left edge so the first button never clips the card padding.
        transformOrigin = TransformOrigin(0f, 0.5f)
      }
      .clip(shape)
      .background(background)
      .border(1.5.dp * d.scale, borderColor, shape)
      .then(if (focusRequester != null) Modifier.focusRequester(focusRequester) else Modifier)
      .clickable(
        interactionSource = interaction,
        indication = null,
        enabled = focusable,
        role = Role.Button,
        onClick = { if (enabled) onClick() },
      )
      .semantics {
        if (!enabled) disabled()
        contentDescription = buildString {
          append(text)
          if (trailingLabel != null) {
            append(", ")
            append(trailingLabel)
          }
          if (!enabled) append(", unavailable")
        }
      }
      .padding(horizontal = d.space5, vertical = d.space4),
    verticalAlignment = Alignment.CenterVertically,
    horizontalArrangement = Arrangement.Center,
  ) {
    if (showProgress) {
      WakeDots(color = contentColor)
      Spacer(Modifier.width(d.space2))
    }
    Text(
      text,
      style = LauncherTextStyles.body.copy(fontSize = 17.sp, lineHeight = 22.sp, fontWeight = FontWeight.Bold),
      color = contentColor,
      maxLines = 1,
    )
    if (trailingLabel != null) {
      Spacer(Modifier.width(d.space2))
      Text(
        trailingLabel,
        style = LauncherTextStyles.metadata.copy(fontSize = 12.sp, lineHeight = 16.sp),
        color = if (focused) TextInverse.copy(alpha = .7f) else contentColor.copy(alpha = .8f),
        maxLines = 1,
      )
    }
  }
}

// -----------------------------------------------------------------------------------------------
// Deck details + wake sequence (right)
// -----------------------------------------------------------------------------------------------

private enum class StepStatus { PENDING, ACTIVE, DONE }

private data class WakeStep(val title: String, val status: StepStatus)

private fun wakeSteps(state: GamingUiState): List<WakeStep> {
  val pending = listOf(
    WakeStep("Wake over Ethernet", StepStatus.PENDING),
    WakeStep("Wait for Steam Deck", StepStatus.PENDING),
    WakeStep("Switch TV to HDMI", StepStatus.PENDING),
  )
  return when (state) {
    is GamingUiState.NotConfigured -> pending
    is GamingUiState.Sleeping, is GamingUiState.Error -> listOf(
      WakeStep("Wake over Ethernet", StepStatus.ACTIVE),
      WakeStep("Wait for Steam Deck", StepStatus.PENDING),
      WakeStep("Switch TV to HDMI", StepStatus.PENDING),
    )
    is GamingUiState.Waking -> listOf(
      WakeStep("Wake over Ethernet", StepStatus.DONE),
      WakeStep("Wait for Steam Deck", StepStatus.ACTIVE),
      WakeStep("Switch TV to HDMI", StepStatus.PENDING),
    )
    is GamingUiState.Online -> listOf(
      WakeStep("Wake over Ethernet", StepStatus.DONE),
      WakeStep("Wait for Steam Deck", StepStatus.DONE),
      WakeStep("Switch TV to HDMI", StepStatus.ACTIVE),
    )
  }
}

@Composable
private fun DetailsPanel(state: GamingUiState, modifier: Modifier = Modifier) {
  val d = LocalLauncherDimens.current
  val shape = RoundedCornerShape(d.mediaRadius)
  val steps = wakeSteps(state)
  Column(
    modifier
      .clip(shape)
      .background(WidgetSurface.copy(alpha = .92f))
      .border(1.dp * d.scale, Outline.copy(alpha = .55f), shape)
      .padding(horizontal = d.space6, vertical = d.space6),
  ) {
    Text("DECK DETAILS", style = LauncherTextStyles.metadata, color = TextSecondary)
    Spacer(Modifier.height(d.space4))
    DetailRow("MAC ADDRESS", state.mac?.trim()?.takeIf { it.isNotEmpty() }?.uppercase() ?: "Not set", mono = true)
    Spacer(Modifier.height(d.space3))
    DetailRow("IP ADDRESS", state.ip?.trim()?.takeIf { it.isNotEmpty() } ?: "Not set", mono = true)
    Spacer(Modifier.height(d.space3))
    DetailRow("HDMI DESTINATION", state.hdmiDestination?.trim()?.takeIf { it.isNotEmpty() }?.uppercase() ?: "Not set")
    Spacer(Modifier.height(d.space5))
    Box(Modifier.fillMaxWidth().height(1.dp * d.scale).background(Outline.copy(alpha = .6f)))
    Spacer(Modifier.height(d.space4))
    Text("WAKE SEQUENCE", style = LauncherTextStyles.metadata, color = TextSecondary)
    Spacer(Modifier.height(d.space3))
    steps.forEachIndexed { index, step ->
      if (index > 0) Spacer(Modifier.height(d.space2))
      WakeStepRow(number = index + 1, step = step)
    }
    Spacer(Modifier.weight(1f))
    Text(
      "Wake-on-LAN is sent to UDP 9 and 7 on the local network. Ethernet dock required.",
      style = LauncherTextStyles.body.copy(fontSize = 13.sp, lineHeight = 18.sp),
      color = TextMuted,
      maxLines = 3,
      overflow = TextOverflow.Ellipsis,
      modifier = Modifier.widthIn(max = 420.dp * d.scale),
    )
  }
}

@Composable
private fun DetailRow(label: String, value: String, mono: Boolean = false) {
  val d = LocalLauncherDimens.current
  Column {
    Text(label, style = LauncherTextStyles.metadata, color = TextMuted)
    Spacer(Modifier.height(2.dp * d.scale))
    Text(
      value,
      style = if (mono) {
        LauncherTextStyles.metadata.copy(fontSize = 15.sp, lineHeight = 20.sp, color = TextPrimary)
      } else {
        LauncherTextStyles.body.copy(fontSize = 18.sp, lineHeight = 24.sp, fontWeight = FontWeight.Bold, color = TextPrimary)
      },
      color = TextPrimary,
      maxLines = 1,
      overflow = TextOverflow.Ellipsis,
    )
  }
}

@Composable
private fun WakeStepRow(number: Int, step: WakeStep) {
  val d = LocalLauncherDimens.current
  val accent = when (step.status) {
    StepStatus.DONE -> FocusIvory
    StepStatus.ACTIVE -> SpeedRed
    StepStatus.PENDING -> Outline
  }
  val titleColor = when (step.status) {
    StepStatus.PENDING -> TextMuted
    StepStatus.ACTIVE -> TextPrimary
    StepStatus.DONE -> TextSecondary
  }
  val badgeColor = if (step.status == StepStatus.ACTIVE) SpeedRed else RaisedSurface
  val numberColor = if (step.status == StepStatus.ACTIVE) TextPrimary else accent
  Row(verticalAlignment = Alignment.CenterVertically) {
    Box(
      Modifier
        .size(26.dp * d.scale)
        .clip(CircleShape)
        .background(badgeColor)
        .border(1.dp * d.scale, accent, CircleShape),
      contentAlignment = Alignment.Center,
    ) {
      Text(
        number.toString(),
        style = LauncherTextStyles.metadata.copy(fontSize = 12.sp, lineHeight = 14.sp),
        color = numberColor,
      )
    }
    Spacer(Modifier.width(d.space3))
    Text(
      step.title,
      style = LauncherTextStyles.body.copy(fontSize = 16.sp, lineHeight = 21.sp, fontWeight = FontWeight.Bold),
      color = titleColor,
      maxLines = 1,
      overflow = TextOverflow.Ellipsis,
    )
  }
}

// -----------------------------------------------------------------------------------------------
// Previews
// -----------------------------------------------------------------------------------------------

@Preview(widthDp = 960, heightDp = 540)
@Composable
private fun GamingScreenSleepingPreview() {
  SpeedTvTheme {
    ContentShell {
      GamingScreen(
        state = GamingUiState.Sleeping(
          mac = "AA:BB:CC:DD:EE:FF",
          ip = "192.168.1.50",
          hdmiDestination = "HDMI 2",
        ),
        onWake = {},
        onSwitchToHdmi = {},
        onOpenSettings = {},
      )
    }
  }
}

@Preview(widthDp = 960, heightDp = 540)
@Composable
private fun GamingScreenNotConfiguredPreview() {
  SpeedTvTheme {
    ContentShell {
      GamingScreen(
        state = GamingUiState.NotConfigured(missingMac = true, missingHdmi = false, hdmiDestination = "HDMI 1"),
        onWake = {},
        onSwitchToHdmi = {},
        onOpenSettings = {},
      )
    }
  }
}

@Preview(widthDp = 960, heightDp = 540)
@Composable
private fun GamingScreenWakingPreview() {
  SpeedTvTheme {
    ContentShell {
      GamingScreen(
        state = GamingUiState.Waking(
          mac = "AA:BB:CC:DD:EE:FF",
          ip = "192.168.1.50",
          hdmiDestination = "HDMI 2",
        ),
        onWake = {},
        onSwitchToHdmi = {},
        onOpenSettings = {},
      )
    }
  }
}
