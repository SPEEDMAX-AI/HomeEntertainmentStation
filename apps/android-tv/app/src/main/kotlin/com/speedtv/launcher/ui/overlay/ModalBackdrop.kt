package com.speedtv.launcher.ui.overlay

import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.testTag
import com.speedtv.launcher.ui.theme.ModalScrim

@Composable
fun ModalBackdrop(onClose: () -> Unit, modifier: Modifier = Modifier) {
  Box(
    modifier
      .fillMaxSize()
      .background(ModalScrim)
      .pointerInput(onClose) { detectTapGestures { onClose() } }
      .testTag("modal_backdrop"),
  )
}
