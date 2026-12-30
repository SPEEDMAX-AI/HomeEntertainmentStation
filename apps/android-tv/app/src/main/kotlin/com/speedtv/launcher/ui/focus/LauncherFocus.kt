package com.speedtv.launcher.ui.focus

import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.clickable
import androidx.compose.foundation.focusable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.relocation.BringIntoViewRequester
import androidx.compose.foundation.relocation.bringIntoViewRequester
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.composed
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusProperties
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import com.speedtv.launcher.ui.LauncherAction
import kotlinx.coroutines.launch

@Stable
class LauncherFocusController {
  private val requesters = mutableMapOf<FocusId, FocusRequester>()

  internal fun register(id: FocusId, requester: FocusRequester) {
    requesters[id] = requester
  }

  internal fun unregister(id: FocusId, requester: FocusRequester) {
    if (requesters[id] === requester) requesters.remove(id)
  }

  fun request(id: FocusId) {
    runCatching { requesters[id]?.requestFocus() }
  }

  fun has(id: FocusId): Boolean = requesters.containsKey(id)
}

val LocalLauncherFocusController = staticCompositionLocalOf { LauncherFocusController() }
val LocalLauncherFocusedId = staticCompositionLocalOf<FocusId> { FocusId.Input("hdmi1") }
val LocalLauncherInteractionEnabled = staticCompositionLocalOf { true }

@OptIn(ExperimentalFoundationApi::class)
fun Modifier.launcherFocus(
  id: FocusId,
  label: String,
  onAction: (LauncherAction) -> Unit,
  onClick: () -> Unit,
  enabled: Boolean = true,
  role: Role = Role.Button,
  bringIntoViewOnFocus: Boolean = true,
): Modifier = composed {
  val controller = LocalLauncherFocusController.current
  val interactionEnabled = LocalLauncherInteractionEnabled.current && enabled
  val requester = remember(id) { FocusRequester() }
  val bringIntoView = remember(id) { BringIntoViewRequester() }
  val scope = rememberCoroutineScope()
  var wasFocused by remember(id) { mutableStateOf(false) }

  DisposableEffect(id, requester) {
    controller.register(id, requester)
    onDispose { controller.unregister(id, requester) }
  }

  this
    .testTag(id.testTag())
    .bringIntoViewRequester(bringIntoView)
    .focusRequester(requester)
    .onFocusChanged { focusState ->
      if (focusState.isFocused && !wasFocused) {
        wasFocused = true
        onAction(LauncherAction.FocusChanged(id))
        if (bringIntoViewOnFocus) scope.launch { bringIntoView.bringIntoView() }
      } else if (!focusState.isFocused) {
        wasFocused = false
      }
    }
    // Note: clickable() already contributes the single focus target for this node.
    // Adding an explicit focusable() before it creates two stacked focus targets and
    // breaks Compose's own DPAD_CENTER activation of the focused item (the key lands on
    // the outer target, which has no click handler).
    .focusProperties { canFocus = interactionEnabled }
    .clickable(
      interactionSource = remember(id) { MutableInteractionSource() },
      indication = null,
      enabled = interactionEnabled,
      role = role,
      onClick = onClick,
    )
    .semantics { contentDescription = label }
}
