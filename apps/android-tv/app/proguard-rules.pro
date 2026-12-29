# Speed TV release rules. AndroidX/Compose ship consumer rules.
# Keep the launcher activity entry point and enum names used in persisted SQLite IDs.
-keep class com.speedtv.launcher.MainActivity { *; }
-keepnames class com.speedtv.launcher.data.** { *; }
-keepnames class com.speedtv.launcher.runtime.domain.model.** { *; }
