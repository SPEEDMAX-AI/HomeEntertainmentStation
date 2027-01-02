# Speed TV QA media fixture

A separate normal-signed Android application (`com.speedtv.qa.mediafixture`) that publishes
demo rows into the device's TvProvider so the launcher (and the desktop GPUI shell that
reads the launcher's `/v1/watching` API) has content to show on an emulator or any device
without streaming apps: **5 Watch Next rows**, **a default preview channel with 5
launchable programs** and **one recommendation for an app that is not installed**.
Speed TV itself never publishes, updates or deletes provider rows.

This is what an AVD needs to answer `/v1/watching` with anything: a fresh Google TV image
has an empty `watch_next_program` / `preview_program` table, so the launcher honestly
returns `total: 0` for both sections.

## What it publishes

| Row | Watch Next type | Program `type` | Progress |
| --- | --- | --- | --- |
| `QA Continue Old` | CONTINUE | MOVIE | 25% watched |
| `QA Continue New` | CONTINUE | TV_EPISODE | 44% watched |
| `QA Next` | NEXT | TV_EPISODE | not started |
| `QA New` | NEW | MOVIE | not started |
| `QA Watchlist` | WATCHLIST | MOVIE | not started |

Every row carries:

- an explicit program `type` — Android 16's provider rejects rows without it
  (`Missing the required column: type`), which is why the first fixture revision failed;
- a seeded poster URL (`https://picsum.photos/seed/speedtv-<key>/640/360`), because the
  launcher's asset proxy only fetches `http(s)`/`content://` artwork (an
  `android.resource://` URI is skipped). Offline devices still publish; cards just render
  without artwork;
- a deep link back into the fixture (`com.speedtv.qa.mediafixture.PLAY`) so tapping a card
  proves deep-link delivery end to end.

The preview channel also draws its own 128×128 logo bitmap: `PreviewChannelHelper` refuses
to publish a channel without a logo (`Failed to add logo, so channel (ID=N) was not
created`).

### The `QA Bad Package` recommendation (G3)

`QA Bad Package` is the sixth recommendation in the same channel. Its intent names an app
nobody installs on a QA device (`com.netflix.ninja`, private action, no component); the
pending `intent` launch URI is `intent:#Intent;action=com.netflix.ninja.action.PLAY;package=com.netflix.ninja;end`.

Why it is built this way:

- **TvProvider stamps `package_name` with the publishing package.** Writing another package
  there (or leaving it blank) does not stick: the provider stores
  `com.speedtv.qa.mediafixture`. So the only way a row can point at another app is the
  `package=` inside its intent URI, and that is what the launcher reports as
  `launch.package` (and the hub sends as `open_intent.params.package` and its app-only
  `onFailure`).
- **The row keeps the fixture's own row ownership** (same preview channel, same publisher),
  so `seed-watching.sh` and `adb uninstall` still clean it up.

The expected result when the hub opens that row is
`{"status":"failed","error":{"code":"INTENT_UNRESOLVED"}}` — both the intent and the
app-only fallback name `com.netflix.ninja`, which is not installed.

## Build

The project is a standalone Gradle build (Gradle 9 / AGP 9). Reuse the launcher's wrapper:

```powershell
$env:JAVA_HOME='C:\Users\xjttt\.jdks\jdk-17.0.21.1+2'
$env:ANDROID_HOME="$env:LOCALAPPDATA\Android\Sdk"
cd apps\android-tv
.\gradlew.bat -p qa\media-fixture assembleDebug --no-daemon
```

Signing: the build falls back to the machine's `~/.android/debug.keystore`. Where that file
is unavailable (CI, sandboxed shells that hide it) generate a throwaway key and point the
build at it:

```bash
keytool -genkeypair -v -keystore /tmp/qa.keystore -storepass android -keypass android \
  -alias qa -keyalg RSA -keysize 2048 -validity 3650 -dname "CN=Speed TV QA"
QA_KEYSTORE_PATH=/tmp/qa.keystore QA_KEYSTORE_PASS=android QA_KEY_ALIAS=qa \
  ./gradlew.bat -p qa/media-fixture assembleDebug --no-daemon
```

The APK lands in `qa/media-fixture/app/build/outputs/apk/debug/app-debug.apk`.

## Install and publish

Use the helper (it also grants `READ_TV_LISTINGS` for the run and prints what the launcher
serves):

```bash
apps/android-tv/qa/seed-watching.sh emulator-5554 \
  apps/android-tv/qa/media-fixture/app/build/outputs/apk/debug/app-debug.apk
```

Or by hand:

```bash
adb -s emulator-5554 pm grant com.speedtv.launcher android.permission.READ_TV_LISTINGS
adb -s emulator-5554 install -r app-debug.apk
adb -s emulator-5554 shell am start -n com.speedtv.qa.mediafixture/.FixtureActivity
adb -s emulator-5554 logcat -d -s QaMediaFixture | tail -3   # QA_FIXTURE_READY ... watchNext=5 recommendations=6 missingApp=com.netflix.ninja
```

Then confirm the launcher's API returns the rows (forward 8788, which is the port the GPUI
shell uses for an emulator device; 8787 is used for a LAN device):

```bash
adb -s emulator-5554 forward tcp:8788 tcp:8787
curl -s "http://127.0.0.1:8788/v1/watching?limit=5"
```

## Cleanup

```bash
adb -s emulator-5554 shell pm revoke com.speedtv.launcher android.permission.READ_TV_LISTINGS
adb -s emulator-5554 uninstall com.speedtv.qa.mediafixture
```

Uninstalling the fixture removes its Watch Next rows and preview channel. Do not request
or grant `ACCESS_ALL_EPG_DATA`; it is privileged and outside the supported product path.
A provider/OEM that rejects normal-app publication is an environment limitation, not a
reason to weaken the reader or fallback assertions.
