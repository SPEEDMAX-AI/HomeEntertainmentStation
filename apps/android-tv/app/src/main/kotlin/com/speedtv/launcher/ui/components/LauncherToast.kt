package com.speedtv.launcher.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import com.speedtv.launcher.R
import com.speedtv.launcher.ui.theme.LauncherTextStyles
import com.speedtv.launcher.ui.theme.LocalLauncherDimens
import com.speedtv.launcher.ui.theme.SpeedRed
import com.speedtv.launcher.ui.theme.WidgetSurface
import kotlinx.coroutines.delay

data class LauncherToast(val generation: Int, val message: String)

@Composable
fun LauncherToastHost(
  toast: LauncherToast?,
  onDismiss: () -> Unit,
  modifier: Modifier = Modifier,
) {
  val d = LocalLauncherDimens.current
  LaunchedEffect(toast?.generation) {
    if (toast != null) {
      delay(d.toastDuration)
      onDismiss()
    }
  }
  if (toast != null) {
    Box(
      modifier.fillMaxSize().padding(bottom = 154.dp * d.scale),
      contentAlignment = Alignment.BottomCenter,
    ) {
      Row(
        Modifier
          .shadow(18.dp * d.scale, RoundedCornerShape(50))
          .clip(RoundedCornerShape(50))
          .background(WidgetSurface)
          .semantics { liveRegion = LiveRegionMode.Polite }
          .testTag("toast")
          .padding(horizontal = d.space5, vertical = d.space3),
        verticalAlignment = Alignment.CenterVertically,
      ) {
        Icon(painterResource(R.drawable.ic_play), null, tint = SpeedRed, modifier = Modifier.size(17.dp * d.scale))
        Spacer(Modifier.width(d.space2))
        Text(toast.message, style = LauncherTextStyles.body, maxLines = 2)
      }
    }
  }
}
