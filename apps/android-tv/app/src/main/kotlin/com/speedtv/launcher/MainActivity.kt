package com.speedtv.launcher

import android.app.admin.DevicePolicyManager
import android.content.ComponentName
import android.content.Intent
import android.content.IntentFilter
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

  override fun onResume() {
    super.onResume()
    applyDeviceOwnerHomePolicy()
  }

  /**
   * Official dedicated-device path: when provisioned as Device Owner, register
   * this activity as the persistent preferred HOME. The stock launcher stays
   * installed and no system package is disabled.
   */
  private fun applyDeviceOwnerHomePolicy() {
    val policy = getSystemService(DevicePolicyManager::class.java) ?: return
    if (!policy.isDeviceOwnerApp(packageName)) return
    val admin = ComponentName(this, SpeedTvDeviceAdminReceiver::class.java)
    val homeFilter = IntentFilter(Intent.ACTION_MAIN).apply {
      addCategory(Intent.CATEGORY_HOME)
      addCategory(Intent.CATEGORY_DEFAULT)
    }
    runCatching {
      policy.addPersistentPreferredActivity(admin, homeFilter, ComponentName(this, MainActivity::class.java))
    }
  }

  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)
    applyDeviceOwnerHomePolicy()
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
