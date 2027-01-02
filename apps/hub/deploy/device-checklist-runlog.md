# Device checklist runlog (§7 M1–M9 on the Arch VM)

One entry per run. Record the `commit=` the shell and the hub printed (`shell:first_frame`,
`hub:start`) — a checklist result only means something for a specific build.

## 2027-01-02 00:30 — VM at hub/shell `b8fc3f8` (folders only, one `movies` source, 13 items)

Driven over HTTP against the running hub (`/v1/action-plans`, `/v1/sessions`, `/control`) — the
shell itself was only observed in the journal. A playing item was `Blender Shorts S01E01`
(a 70 s episode, so `positionMs` moves fast enough to read).

| # | Result | Evidence |
|---|---|---|
| M1 mpv reacts to no key | **pass** (flags) / key press unverified | `pgrep -af mpv` → `--no-config --input-default-bindings=no --no-osc --no-input-cursor --no-input-terminal --no-terminal --idle=no --audio-fallback-to-null=yes --force-window=yes --keep-open=no --resume-playback=no --osd-level=0 --input-ipc-server=/run/user/1000/hes/mpv-ses_….sock --fullscreen`. `POST /v1/sessions/<id>/control {"op":"pause"}` → 204, `/v1/sessions` then shows `"paused":true`, journal `INFO session control session=ses_… op=pause`. The key press half could not be driven here (see "Key injection" below) |
| M2 shell keeps the keyboard | **blocked** | needs a key press; see "Key injection" |
| M3 control ops reach mpv | **pass** | `{"op":"seek","deltaMs":-10000}` → 204, `positionMs` 31792 → 20500; `{"op":"stop"}` → 204, `/v1/sessions` `[]`, `pgrep -c mpv` 0, no `*.sock` left in `$XDG_RUNTIME_DIR/hes/`; `select_track` not exercised (the fixture has no subtitle track) |
| M4 BACK stops and returns home | **blocked** | needs a key press |
| M5 long-press 320/200 is the shell's | **blocked** | needs a key press |
| M6 hub restart leaves the film playing | **pass** | `systemctl --user restart hes-hub`: mpv pid **323410 before and after**, `/v1/sessions` lists `ses_b8cd4b0b945c` again at `positionMs 20500` (adopted from `mpv-<short>.session.json`) |
| M7 no audio device does not fail playback | **pass** | the VM has no usable PCM (ALSA prints `Unknown PCM default`); mpv runs with `--audio-fallback-to-null=yes`, `positionMs` advances, `GET /v1/sources` stays `state:"active"` with no `error` copy |
| M8 lock screen default off | **pass with a caveat** | `GET /v1/lock` → `{"enabled":false,"pinSet":true,"locked":false}` and the shell comes up on home. **`pinSet` is `true`** because an earlier QA PIN test set one and there is no API to clear a PIN (setting an empty PIN is a 400) — the真 default `pinSet:false` needs a fresh `hub.db`. The `shell:lock` lines in this journal are from those earlier enabled runs (`shell:lock state=locked` at 00:26/00:27); a shell started with `enabled:false` logs none |
| M9 retro cores/BIOS found | **blocked** | the VM has no `retro` source, and `POST /v1/sources` accepts only `folder`/`steam`/`live` — a retro (or remote-library) source has to be declared in `hub.toml` `[[sources]]` and the hub restarted. Procedure and expectations are in §8 |

### Key injection on this VM (why M2/M4/M5 are blocked, and what would unblock them)

- `wtype -k space` → `Compositor does not support the virtual keyboard protocol` (KWin here does
  not expose `zwp_virtual_keyboard`), so the Wayland route is out.
- `ydotool` is installed and `ydotoold` is running, but the client cannot reach it:
  `failed to connect socket /run/user/1000/.ydotool_socket: No such file or directory`. Starting
  `ydotoold` with `--socket-path /run/user/1000/.ydotool_socket` (and `YDOTOOL_SOCKET` pointing at
  the same path) is the one-line fix; it has to run as the session user so it can open
  `/dev/uinput`.
- The path QA uses already works and needs no daemon: the virtual **gamepad** (`~/pad-bridge.py`
  + the host wrapper `scripts/vm-pad-bridge.ps1`) sends uinput events the shell reads as a
  controller — D-pad right/left for M5, OK for confirm, BACK for M4/M2.

## 2027-01-02 00:34 — VM at hub/shell `812c53f`, virtual pad driven by the checklist itself

Input came from a virtual pad built with `UInput` (`ABS_HAT0X` for the D-pad, `BTN_SOUTH` = OK,
`BTN_EAST` = BACK) — the same device shape `~/pad-bridge.py` creates, but without its pidfile so
it cannot fight the host bridge. Journal times below are `journalctl -o short-precise`.

| # | Result | Evidence |
|---|---|---|
| M2 shell keeps input while mpv is fullscreen | **pass** | Short OK on the focused card → `shell:action_sent item=f392bb89…`, `shell:sound name=ok`, session `ses_3488cf5ba138` playing with `mpv` running fullscreen; the next pad press (BACK) still reached the shell and produced `shell:control op=stop` |
| M4 BACK stops and returns home | **pass** | `shell:control op=stop` at 00:34:19.271, `shell:sound name=back` at 00:34:19.405, `/v1/sessions` `[]`, `pgrep -cf "^mpv "` 0 — the film is gone and the shell is back on the home screen |
| M5 long-press OK | **pass** | Hold OK 0.8 s → exactly **one** `shell:sound name=ok` (00:34:13.030) and **zero** `shell:action_sent`; a short OK 1.5 s later did send the action (00:34:14.520) |
| M5 D-pad repeat 320/200 | **not measured here** | my pad's D-pad produced **no** `shell:focus` and no `edge` sound, whether sent as `ABS_HAT0X` ±1 or as `BTN_DPAD_RIGHT` — while the same pad's `BTN_SOUTH`/`BTN_EAST` worked in the same run. So the D-pad half of the mapping is not exercised by this harness. QA's O-1 covers the timing itself (first repeat ≈378 ms, then ≈200 ms, measured on the host pad bridge); re-run that one on this build through the host bridge if the timing is ever in doubt |

Note for the next run: `~/pad-bridge.py` kills the previous instance through `/run/pad-bridge.pid`,
so a second bridge started by hand will silently take the pad away from the host wrapper. The
checklist pad above avoids the pidfile for exactly that reason.

## 2027-01-02 00:35 — M9: retro precheck on the VM (hub `812c53f`)

Fixture built under `~/hes-fixtures/retro-probe/` (not QA's material): `roms/nes/Test Game.nes`,
`roms/psx/Test Disc.cue`, `cores/mesen_libretro.so` + `cores/pcsx_rearmed_libretro.so`,
an empty `bios/`. The source was declared in `~/.config/hes/hub.toml` (the only way to add a
retro source — `POST /v1/sources` accepts `folder`/`steam`/`live`), the hub restarted, and
`GET /v1/search?q=Test` read back. Then the fixture and the source were removed again.

**Phase 1 — explicit `options.coresDir` / `options.biosDir`:**

| item | `runnable` | `actions` | `retro` |
|---|---|---|---|
| `Test Game` (nes, core present, no BIOS needed) | `ok:true` | `["play"]` | `coreState:ready`, `biosState:ready` |
| `Test Disc` (psx, core present, BIOS dir empty) | `ok:false`, `reasonCode:"missing-bios"` | **`[]`** | `coreState:ready`, `biosState:missing` |

**Phase 2 — no `options` at all, only `~/.config/retroarch/cores/mesen_libretro.so` on disk
(the Linux convention from §8):**

| item | `runnable` | `actions` | `retro` |
|---|---|---|---|
| `Test Game` | `ok:true` | `["play"]` | `coreState:ready`, `biosState:ready` |
| `Test Disc` (no `pcsx_rearmed` anywhere) | `ok:false`, `reasonCode:"missing-core"` | **`[]`** | `coreState:missing`, `biosState:missing` |

So §8's two claims hold on the device: the Linux convention directory is found with no
configuration (`Test Game` stayed playable from `~/.config/retroarch/cores` alone), and a game
whose core or BIOS is missing carries `missing-core` / `missing-bios` **and no play offer**, so
no plan can be built for it. Retro items do not appear in any home row yet (the retro row is a
separate feature), they were read through `/v1/search`.

Cleanup after the run: `DELETE /v1/sources/retro-probe` (204) before removing the `[[sources]]`
block from `hub.toml` (a source dropped from the config file is not removed from the store by
itself - the record stays `enabled`, so disable it through the API first), then the fixture
directories were deleted and the hub restarted. `/v1/sources` is back to `movies` (active) and
`emby` (error); `/v1/search?q=Test` is empty.

Side observation from the same window: the `emby` source on this VM is in `state:"error"` and
`GET /v1/sources` carries the error copy
(`{"title":"Emby is not answering","body":"... The 43 items from the last scan are still listed,
but they cannot play until it is back.","action":"Try again"}`) - the `SourceEntry.error` contract
working against a real failing source.

## 2027-01-02 00:38 — K7 (wake while locked) on the VM: **cannot be tested here**

Setup, all measured on hub/shell `2d1e0eb`:

```sh
curl -XPUT localhost:8787/v1/lock/pin -d '{"pin":"1234"}'   # 204
curl -XPUT localhost:8787/v1/lock -d '{"enabled":true}'     # 204
systemctl --user restart hes-shell                          # 1 line: shell:lock state=locked t=428
curl -s localhost:8787/v1/lock                              # {"enabled":true,"pinSet":true,"locked":true}
# start something playing, then try to sleep:
sudo rtcwake -m mem -s 20        # S3:  the ssh connection drops, QEMU exits
sudo rtcwake -m freeze -s 15     # s2idle: the same
```

What happened, in both cases:

- the **guest journal for that boot ends at the `sudo rtcwake` line** — there is no
  `PM: suspend entry`, no `Freezing user space processes`, no `ACPI: Waking` (checked with
  `journalctl -b -1` after the reboot): the guest never got as far as reporting a suspend;
- on the host the **QEMU process is gone** (`Get-Process qemu-system-x86_64` → nothing) and
  `127.0.0.1:2222` answers `Connection refused`, so nothing comes back to wake;
- the VM had to be started again with `run-vm.ps1 -Gui`; the guest then boots normally and
  `lock.json` survives (`{"enabled":true,"pinSet":true,"locked":true}` right after the reboot,
  the shell comes up on the lock screen — that part, "a restarted shell is locked", is K2 and
  already passes).

So **S3 and s2idle both take the VM down** under this QEMU setup (`-accel whpx -machine q35`),
and K7's "sleep, wake, still locked" cannot be exercised on it. What would make it testable:

- the same run on real hardware (the Deck or the TV box) — `rtcwake -m mem -s 20` needs no
  special tooling there, or use the suspend entry in the shell; or
- a QEMU launch without WHPX (`-accel tcg`, very slow boot) or a different machine type, to see
  whether the crash is the accelerator rather than the guest.

Cleanup done: `PUT /v1/lock {"enabled":false}` → 204 (`{"enabled":false,"pinSet":true,"locked":false}`)
and `systemctl --user restart hes-shell`, so the VM is not sitting on a lock screen behind a PIN
(`pinSet` stays `true`: no API clears a PIN, same caveat as M8).
