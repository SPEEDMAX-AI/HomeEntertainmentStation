# Watching data for the GPUI shell (and how to make a GTV AVD serve it)

The desktop GPUI shell (`apps/desktop/gpui`) does not read Android TV data directly. It
reads the launcher's Watching API:

| Base | Used for |
| --- | --- |
| `http://127.0.0.1:8788` | an `emulator-*` serial (`model::ensure_forward` maps `tcp:8788 → device tcp:8787`) |
| `http://127.0.0.1:8787` | a LAN device such as the TCL TV (forwarded with `adb -s <serial> forward tcp:8787 tcp:8787`) |
| `WATCHING_API_URL` | explicit override |

`fetch_watching()` returns `None` when both `continue-watching` and `recommended` are empty,
and the shell then shows `LAUNCHER OFFLINE — SAMPLE DATA`. That is why a device whose
TvProvider has no rows looks "offline" even though `/v1/health` answers.

## A fresh Google TV AVD has no Watch Next rows

On a clean AVD (`sdk_google_atv64_amati_x86_64`):

- `content://android.media.tv/watch_next_program` and `preview_program` are empty;
- `READ_TV_LISTINGS` is declared by the launcher but **not granted** until
  `adb shell pm grant com.speedtv.launcher android.permission.READ_TV_LISTINGS`;
- after the grant, the AVD's preinstalled YouTube TV publishes recommendation rows
  (~37), but Continue watching stays empty because nothing has been watched there.

Publish demo rows with the QA fixture (`apps/android-tv/qa/media-fixture`), which writes
5 Watch Next rows plus a preview channel with 5 programs:

```bash
apps/android-tv/qa/seed-watching.sh emulator-5554 \
  apps/android-tv/qa/media-fixture/app/build/outputs/apk/debug/app-debug.apk
```

Expect `QA_FIXTURE_READY ... watchNext=5 recommendations=5` and then `total: 5` /
`total: 37` from `/v1/watching`. The fixture rows survive an emulator restart (userdata is
persisted); uninstalling the fixture (`adb uninstall com.speedtv.qa.mediafixture`) removes
them. The fixture is for exercising the Watch Next card layout only; it is not real data,
so uninstall it before judging what a device actually offers.

## Real data on the AVD

The AVD has a signed-in Google account, so real TV apps can be installed from its Play
Store. What they publish into TvProvider is what the launcher shows (no fixture needed):

| App | Package | Publishes |
| --- | --- | --- |
| YouTube TV (preinstalled) | `com.google.android.youtube.tv` | preview channel rows (~32) |
| Haystack News | `com.haystack.android` | preview channel rows (78+ on the lab AVD, 150 total recommended) |
| Tubi | `com.tubitv` | nothing in TvProvider; sharing its history goes through Google's cloud "Continue watching", so Watch Next stays untouched |

Watching a title in Tubi or a Haystack clip does **not** create a `watch_next_program` row,
so Continue watching on the AVD is honestly empty (`rows=0` in the `SpeedTV` log) until an
app that publishes Watch Next is used. Apps that do publish it (Netflix, Prime Video, Max)
need an account and DRM certification, so they are not installable on this emulator.

The launcher used to paper over that empty section with sample cards (Dune, The Last of Us,
The Batman, Interstellar) because both the repository and the ViewModel kept fallback
content; it now shows `Nothing to continue watching`. Driving a real app by hand on the
headless AVD is `adb shell monkey -p <package> -c android.intent.category.LEANBACK_LAUNCHER 1`
plus `input keyevent`/`input tap` (TV apps ignore taps on non-Compose surfaces; `DPAD_*` +
`CENTER` is reliable).

## The API runs in a foreground service

`WatchingApiService` owns the server (`127.0.0.1:8787`) and observes the repository itself; it
is started from `MainActivity.onCreate` and enters the foreground with the `specialUse` type
(`FOREGROUND_SERVICE` + `FOREGROUND_SERVICE_SPECIAL_USE`, channel `watching_api`).

Before that, the server lived in the activity: Android's cached-app freezer stopped the
launcher's threads as soon as another app (Tubi, Haystack, the stock launcher) was on screen,
so the socket stayed in `LISTEN` and the kernel accepted connections while the handler threads
never ran — `curl` through the adb forward timed out (`http=000`) even though `ps` still
showed `com.speedtv.launcher`. Measured on `emulator-5554` with the service installed: with
Tubi in the foreground for 40+ seconds, `/v1/watching?limit=40` answered `200` and an artwork
URL from that payload answered `200 image/jpeg 57906`.

If the API ever stops answering, check the service before blaming the client:

```bash
adb -s emulator-5554 shell "dumpsys activity services com.speedtv.launcher | grep -E 'ServiceRecord|isForeground'"
```

Expect `isForeground=true` and `types=0x40000000` (special use). `am force-stop` kills the
service too; opening the launcher (`am start -n com.speedtv.launcher/.MainActivity`) starts it
again.

## Artwork URLs follow the request Host

`WatchingApiServer` used to build asset URLs with `WatchingApi.baseUrl(actualPort)` —
always `http://127.0.0.1:8787`, the port it binds on the device. A client reaching the API
through an adb forward on another local port (the emulator mapping uses 8788) got artwork
URLs pointing at 8787, where nothing was listening, so cards fell back to letter
placeholders.

`assetBaseUrlFor(headers["host"], port)` now echoes the request's `Host` header, so a
client that reads `/v1/watching` on `127.0.0.1:8788` receives
`http://127.0.0.1:8788/v1/assets/...`, and the artwork resolves over the same forward. One
forward per device is enough again:

```bash
adb -s emulator-5554 forward tcp:8788 tcp:8787   # API + artwork (GPUI's emulator port)
```

A malformed or missing `Host` falls back to the listen address.

## Device token, LAN binding and `/d1/execute` (v0.2)

The v0.2 hub drives deeplinks on the TV through the same server (`POST /d1/execute`,
`04-device-protocol §2.5.8`). That needs two device settings, written from `am start` extras
into `speedtv_settings` (never hardcoded, never logged):

```bash
adb -s emulator-5554 shell am start -n com.speedtv.launcher/.MainActivity \
  --es watching_api_host 0.0.0.0 --es watching_api_token <token>
```

`<token>` is whatever value is configured on the device (`watching_api_token`); keep the real
value out of the repository — read it from the device setting or a local env var on the hub
side.

- `watching_api_host=0.0.0.0` opens the server to the LAN; without a token the service refuses
  that host and stays on `127.0.0.1`.
- With a token: `POST /d1/execute` always needs `Authorization: Bearer <token>`; once bound off
  loopback, `GET /v1/watching` and `GET /v1/assets/...` need it too. `GET /v1/health` stays
  anonymous. Full matrix and `/d1/execute` body/error codes: `docs/desktop/launcher-watching-api.md`.
- Android blocks background activity starts, so a deeplink only really launches when the
  launcher is on screen **or** holds "Display over other apps":
  `adb -s emulator-5554 shell appops set com.speedtv.launcher SYSTEM_ALERT_WINDOW allow`.
  Without it the API answers `status=failed, error.code=BACKGROUND_BLOCKED` instead of lying.

**Which address a client on the VM uses.** The AVD sits behind emulator NAT, so the VM cannot
reach its `10.0.2.x` address. Reach it through the VM's adb server instead (this is what QA's
`[[devices]] url` should be, together with the same device token; the `token` value is not kept
in this repository):

```bash
adb -s emulator-5554 forward tcp:8788 tcp:8787   # then: url = "http://127.0.0.1:8788"
```

A real TV on the LAN is reached directly at `http://<tv-ip>:8787` (that is the case
`watching_api_host=0.0.0.0` exists for).

## Do not attach the physical TV implicitly

A `adb connect <TV-IP>:5555` from the VM works (the VM carries the host's adb key) and the
TCL TV really does serve ~36 Continue watching / ~237 Recommended rows — but connecting to
the living-room TV has visible side effects and is not part of any automatic flow. Use the
AVD above for GPUI data unless someone explicitly asks for the TV.

## VM side

The scripts that run inside the Arch VM live in this repository under
`apps/desktop/scripts/vm` (they used to exist only at `~/` on the VM and were lost on a
rebuild). The one-shot reload after changing forwards is `pkill -x relay-tv-gpui`: the
kiosk `tvui-session.sh` restarts the shell, which re-reads the model on start.
