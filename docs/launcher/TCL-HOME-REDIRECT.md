# TCL Google TV Home redirect (non-destructive)

Verified on TCL Google TV 14 (`Smart_TV_Pro` / `G08_4K_US`), Dec 2026, with a Google account signed in.

## How it works

TCL firmware resolves the Home key to its highest-priority HOME activity and ignores
Android's preferred-Home setting and the `ROLE_HOME` holder. Disabling or hiding
LauncherX/SetupWraith destabilised the TV earlier, so Speed TV uses the same
non-destructive approach as CleanMyTV (`KeyService` stock redirect) and Projectivy:

- `HomeRedirectService` (AccessibilityService) watches `TYPE_WINDOW_STATE_CHANGED` only.
- When `com.google.android.apps.tv.launcherx/.home.HomeActivity` appears, it starts
  `MainActivity` with `NEW_TASK | REORDER_TO_FRONT | SINGLE_TOP` and retries at
  250 ms, 1.2 s and 5.3 s (LauncherX sometimes restarts behind the launcher).
- Pending retries are cancelled when another app's window appears, so launching Netflix
  is not interrupted. Assistant/Gemini (`com.google.android.katniss`) result windows
  are left alone.
- No stock package is hidden, suspended or disabled; turning the accessibility service
  off restores stock Google TV Home immediately.

## TCL AppBootPolicy whitelist

TCL's `TclAppBoot` only binds accessibility/auto-start services for packages in its
`AppBootPolicy` (`content://com.tcl.providers.config/AppBootPolicy`). Speed TV's package
was added to `autoStartWhiteList.packageName` and `assocStartWhiteList.packageName`
(nothing else changed). `appops set com.speedtv.launcher AUTO_START allow` is also set.

Backup and modified policy are in `artifacts/qa/tcl/` and on the TV at
`/data/local/tmp/appbootpolicy-original.json` and `/data/local/tmp/appbootpolicy-speedtv.json`.

Write command (helper dex from https://gist.github.com/YuhiAida/c1b21db6705a62623800531b8bca2384):

```bash
adb push artifacts/qa/tcl/tclcfg.dex /data/local/tmp/tclcfg.dex
adb push artifacts/qa/tcl/appbootpolicy-with-speedtv.json /data/local/tmp/appbootpolicy.json
adb shell "CLASSPATH=/data/local/tmp/tclcfg.dex app_process /system/bin Fix 'content://com.tcl.providers.config/AppBootPolicy' config_content /data/local/tmp/appbootpolicy.json 0"
```

Enable accessibility:

```bash
adb shell settings put secure enabled_accessibility_services com.speedtv.launcher/com.speedtv.launcher.HomeRedirectService
adb shell settings put secure accessibility_enabled 1
```

## Restore stock behaviour

Turn Speed TV off under **Settings -> Accessibility -> Speed TV**, or run:

```bash
adb shell settings put secure accessibility_enabled 0
adb shell settings put secure enabled_accessibility_services ""
```

Restore the original TCL policy (replaces the file above with `appbootpolicy-original.json`):

```bash
adb shell "CLASSPATH=/data/local/tmp/tclcfg.dex app_process /system/bin Fix 'content://com.tcl.providers.config/AppBootPolicy' config_content /data/local/tmp/appbootpolicy-original.json 0"
```

## Caveats

- TCL can overwrite `AppBootPolicy` from its cloud service after a firmware update; re-apply
  the helper command if accessibility stops binding after an update.
- The service was verified bound and redirecting on the live TV; behaviour after a cold
  reboot still needs a reboot check. If TCL clears accessibility at boot, re-enable it in
  Settings -> Accessibility or re-apply the policy.
- Google TV/Android updates have occasionally broken Projectivy's override; the same
  fallback applies here (Speed TV remains usable from the Apps row).
