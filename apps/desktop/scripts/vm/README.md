# Arch VM scripts (the GTV dev / kiosk environment)

These scripts are the source of truth for the helper scripts that live in the Arch Linux
QEMU VM (`arch@127.0.0.1:2222`) at `~/`. They were originally written straight on the VM,
which means a rebuilt VM lost them; edit them here and copy them over instead.

| Script | VM path | What it does |
| --- | --- | --- |
| `start-gtv-emulator.sh` | `~/start-gtv-emulator.sh` | Boots the `gtv2` Google TV AVD inside the VM and keeps its window filling the screen. Run it from the kiosk session when the TV UI itself should be visible; for a data-only emitter run the emulator headless instead (`-no-window`). |
| `start-tvui.sh` | `~/start-tvui.sh` | SDDM autologin session: `kwin_wayland --xwayland --no-lockscreen` with the GPUI shell as its only client. |
| `tvui-session.sh` | `~/tvui-session.sh` | Finds Xwayland, runs `~/gpui/target/release/relay-tv-gpui` with `ADB_PATH=/usr/bin/adb`, restarts it on exit, and exits when KWin is gone. |
| `run-gpui.sh` | `~/run-gpui.sh` | Runs the GPUI shell inside a running Plasma session (no kiosk). |
| `ydo.sh` | `~/ydo.sh` | Sends one key through ydotool (used to drive the VM UI from scripts). |
| `shot.sh` | `~/shot.sh` | Screenshots the GPUI window via spectacle after activating it with a KWin script. |

## GPUI data source on the VM

The GPUI shell reads the launcher's Watching API at `127.0.0.1:8787` (a LAN device such as
the TCL TV) or `127.0.0.1:8788` (an `emulator-*` serial, forwarded automatically by
`model::ensure_forward`). A fresh Google TV AVD has an empty TvProvider, so
`/v1/watching` returns `total: 0` and the shell falls back to sample data; see
`apps/android-tv/qa/media-fixture` for the fixture that publishes rows on an AVD.

## Deploying

```bash
scp -P 2222 apps/desktop/scripts/vm/*.sh arch@127.0.0.1:~/   # or the QEMU hostfwd port
ssh -p 2222 arch@127.0.0.1 'chmod +x ~/start-tvui.sh ~/tvui-session.sh ~/start-gtv-emulator.sh ~/run-gpui.sh ~/ydo.sh ~/shot.sh'
```
