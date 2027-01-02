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
