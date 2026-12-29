package com.speedtv.launcher

import android.app.admin.DeviceAdminReceiver

/**
 * Device Owner receiver for dedicated-TV provisioning. The app never requests
 * destructive policies; ownership is used only to register Speed TV as the
 * persistent preferred Home activity through DevicePolicyManager.
 */
class SpeedTvDeviceAdminReceiver : DeviceAdminReceiver()
