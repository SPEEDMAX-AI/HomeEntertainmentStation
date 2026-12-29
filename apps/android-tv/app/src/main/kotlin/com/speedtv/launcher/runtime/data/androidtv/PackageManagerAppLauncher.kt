package com.speedtv.launcher.runtime.data.androidtv

import android.content.ActivityNotFoundException
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import com.speedtv.launcher.runtime.data.RuntimeDispatchers
import com.speedtv.launcher.runtime.domain.ActionResult
import com.speedtv.launcher.runtime.domain.ProviderError
import com.speedtv.launcher.runtime.domain.ProviderErrorReason
import com.speedtv.launcher.runtime.domain.providers.AppLauncher
import com.speedtv.launcher.runtime.domain.toProviderError
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.withContext

class PackageManagerAppLauncher(
  context: Context,
  private val dispatchers: RuntimeDispatchers = RuntimeDispatchers.Default,
) : AppLauncher {
  private val appContext = context.applicationContext

  override suspend fun launch(appId: String): ActionResult = withContext(dispatchers.io) {
    try {
      val component = ComponentName.unflattenFromString(appId)
        ?: return@withContext failure("App component is malformed")
      val manager = appContext.packageManager
      val activity = if (Build.VERSION.SDK_INT >= 33) {
        manager.getActivityInfo(component, PackageManager.ComponentInfoFlags.of(0L))
      } else {
        @Suppress("DEPRECATION") manager.getActivityInfo(component, 0)
      }
      if (!activity.enabled || !activity.applicationInfo.enabled || !activity.exported) {
        return@withContext failure("App component is disabled or not launchable")
      }
      val intent = Intent(Intent.ACTION_MAIN)
        .addCategory(Intent.CATEGORY_LEANBACK_LAUNCHER)
        .setComponent(component)
        .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_RESET_TASK_IF_NEEDED)
      appContext.startActivity(intent)
      ActionResult.Success
    } catch (cancellation: CancellationException) {
      throw cancellation
    } catch (_: ActivityNotFoundException) {
      failure("App activity is no longer installed")
    } catch (_: PackageManager.NameNotFoundException) {
      failure("App component is no longer installed")
    } catch (error: Exception) {
      ActionResult.Failure(error.toProviderError())
    }
  }

  private fun failure(diagnostic: String) = ActionResult.Failure(
    ProviderError(ProviderErrorReason.UNAVAILABLE, diagnostic),
  )
}
