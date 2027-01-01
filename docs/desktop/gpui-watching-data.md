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
persisted); uninstalling the fixture removes them.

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
