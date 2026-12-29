package com.speedtv.launcher

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.OnBackPressedCallback
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.viewModels
import com.speedtv.launcher.runtime.data.RuntimeGraph
import com.speedtv.launcher.ui.LauncherAction
import com.speedtv.launcher.ui.LauncherScreen
import com.speedtv.launcher.ui.LauncherViewModel
import com.speedtv.launcher.ui.LauncherViewModelFactory
import com.speedtv.launcher.ui.theme.SpeedTvTheme

class MainActivity : ComponentActivity() {
  private val runtimeGraph: RuntimeGraph by lazy(LazyThreadSafetyMode.NONE) {
    RuntimeGraph.getInstance(applicationContext)
  }
  private val viewModel: LauncherViewModel by viewModels {
    LauncherViewModelFactory(runtimeGraph)
  }

  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)
    onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
      override fun handleOnBackPressed() {
        // This mock never finishes on Back; the ViewModel owns overlay dismissal.
        viewModel.onAction(LauncherAction.CloseOverlay)
      }
    })
    enableEdgeToEdge()
    setContent {
      SpeedTvTheme { LauncherScreen(viewModel) }
    }
  }
}
