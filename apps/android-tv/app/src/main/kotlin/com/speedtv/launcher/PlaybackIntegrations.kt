package com.speedtv.launcher

import android.service.notification.NotificationListenerService

/**
 * User-enabled notification access unlocks MediaSessionManager.getActiveSessions.
 * The service itself exposes no notification content; it only satisfies the
 * platform's trusted listener component requirement.
 */
class LauncherNotificationListener : NotificationListenerService()
