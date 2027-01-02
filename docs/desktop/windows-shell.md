# The shell on Windows: what does not work, and what it would take

Windows is a **development host** for `hes-shell`, not a target: the product runs
on the Linux TV box (kiosk, Wayland/KWin, mpv). This page is the factual
catalogue of the places where the shell or the hub behaves differently on
Windows, what evidence there is for each, and which of them are only annoying on
a dev box as opposed to real product gaps.

Tooling for driving the shell here: [`apps/shell/scripts/windows/`](../../apps/shell/scripts/windows/README.md).
Screenshots from the checks below: `artifacts/qa/v0.2/windows-local/` (local
Windows checks, **not** VM acceptance evidence).

What the checks ran against: `origin/dev` `ff01ac4` / `684eb83`, release builds
of `hes-shell` and `hes-hub`, Windows 11, AMD/NVIDIA GPU, display at 150 %
scaling, en-US keyboard layout.

## Summary

| # | Gap | Evidence | Kind |
| --- | --- | --- | --- |
| 1 | Playback does not happen: the hub's player is a Unix-only module | hub log `WARN playback needs a unix host; ending the session`, `gap-play-shows-nothing.png` | **product gap** |
| 2 | The transparent playback window cannot work | code + `gap-play-shows-nothing.png` | **product gap** |
| 3 | Sleep / Restart / Power off run `systemctl` | `gap-sleep-no-systemctl.png` | **product gap** |
| 4 | A 1600x900 logical window is 2400x1350 px at 150 %, larger than the desktop; a *screen* capture clips the top bar | `s0-home.png` vs the clipped capture in `docs` history | dev-only |
| 5 | `/` cannot be injected (key arrives as nothing) | `MapVirtualKeyW(VK_OEM_2, VK_TO_CHAR) == 0` | dev-only |
| 6 | `SendInput` is refused in a non-interactive session | `SendInput` returned 0 | dev-only |
| 7 | No journald: the `shell:*` lines are just process stdout | `drive.ps1` redirects them | dev-only |
| 8 | Gamepad is XInput (gilrs) only; not exercised here | code reading, no pad on the machine | product question |

Three bugs were found *by* these checks that are not Windows-specific; they are
in the last section because they block the same screens everywhere.

---

## 1. Playback does not happen on Windows

The player is an external `mpv` process talked to over a **Unix socket**
(`--input-ipc-server`), started in its own session with `setsid`. All of it is
`#[cfg(unix)]`:

- `apps/hub/crates/hes-media/src/lib.rs` exposes `mpv` only under `#[cfg(unix)]`.
- `apps/hub/crates/hes-hub/src/executor.rs` has a `#[cfg(not(unix))]` stub:
  `start_playback` ends the session at once with `PlaybackSignal::Failed`,
  `control` answers 404, `reattach` is a no-op, `launch_steam` is a stub.

So the hub *does* build and run on Windows (data, routes, sources, lock, home
all work) and it *does* accept a plan — then immediately fails the session.
What the shell shows:

```text
shell:action_sent item=90ecd290-d611-4a0b-b787-2c5b2dd8c29e t=71521   # OK on a movie card
hub.log: WARN playback needs a unix host; ending the session session=ses_0823f92e6d8a
```

1.5 s later `gap-play-shows-nothing.png`: the window is in its playing state
(no wallpaper, no cards) and paints **nothing** — a black area over part of the
stale frame, no picture and no control bar. A few seconds later the shell is
back on the home screen with the focus where it was and **no message at all**
(`gap-play-later.png`).

A Windows product build would need a different player path (an embedded
renderer, or a Windows IPC — named pipe / TCP instead of the Unix socket — plus a
windowed `mpv` whose window the shell does not own). Until then "OK on a card"
is a no-op on this host.

## 2. The see-through playback window cannot work

On Linux the shell makes its own window transparent while a session runs and
lets `mpv`'s fullscreen window show through (`main.rs`, the `playing_now` block
around `set_background_appearance`). Two independent problems on Windows:

1. **The surface is not see-through.** The shell's own comment says the Windows
   backend has no `set_background_appearance` at all. That is not quite right
   for gpui 0.3.0: `gpui_platform_windows-0.3.0/src/window.rs:936` implements it
   as the undocumented `SetWindowCompositionAttribute(hwnd, …, 2)`
   (`ACCENT_ENABLE_TRANSPARENTGRADIENT`), and the D3D11 renderer does clear to
   `[0, 0, 0, 0]` for any non-`Opaque` appearance
   (`gpui_renderer_d3d11-0.3.0/src/directx_renderer.rs:425`). But the window is
   created `WS_EX_NOREDIRECTIONBITMAP` and presents through DirectComposition
   with a `CreateSwapChainForComposition` / `DXGI_ALPHA_MODE_PREMULTIPLIED`
   swapchain (`directx_renderer.rs:1410`), where the old accent-policy trick
   does nothing.
2. **There is no second window to see through to** (gap 1).

Observed support for (1): in the brief playing state the window shows black, not
the desktop (`gap-play-shows-nothing.png`). Runtime verification of the
composition path would need a held playing state, which cannot be produced here.
If a Windows build mattered, the decision is *how* the shell and the player share
the screen at all — the Linux answer (transparent shell over an external mpv
window) does not port.

## 3. Sleep / Restart / Power off call `systemctl`

The quick menu's three platform actions go to `systemctl suspend|reboot|poweroff`
(`platform_action` in `main.rs`) instead of a hub `ActionPlan` (CONTRACT A12).
On Windows there is no `systemctl`, and the shell says so:

`gap-sleep-no-systemctl.png` — bottom-left notice `COULD NOT SUSPEND: program not found`.

On the TV this is the right thing; a Windows build would need `SetSuspendState` /
`InitiateSystemShutdownEx` behind the same three verbs.

## 4. 150 % display scaling: the window is bigger than the desktop

`RELAY_WINDOWED=1` asks GPUI for a 1600x900 **logical** window. At 150 % display
scaling that is a 2400x1350 pixel window; on this 2560x1440 desktop GPUI places
it at (709, 341), so 571 px on the right and 307 px at the bottom are off the
screen. `drive.ps1` prints this (it compares the window rect with its monitor).

Any **screen** screenshot (the hand-made ones, a Snipping Tool grab) therefore
clips the right edge of the top bar — which is very likely what the "top bar's
right edge is clipped on Windows" report was. Capturing the window's own pixels
at full size shows the bar complete: `Search`, the `Online` dot and label, and
the clock, with the 88-unit right padding intact (`s0-home.png`, measured:
the clock ends ≈137 px before the window's right edge and the padding is
`SCREEN_PAD_X = 88` design units = 110 px).

Workarounds, both in the tool: `-WindowSize 1600x900` resizes the client area to
1600x900 *physical* pixels (the shell derives its UI scale from the viewport, so
the design canvas is still 1920x1080 units); or run at 100 % scaling.

## 5. `/` cannot be injected

`MapVirtualKeyW(VK_OEM_2, MAPVK_VK_TO_CHAR)` returns 0 on this machine (layout
`00000409`, en-US), so `gpui_platform_windows`' `get_key_from_vkey` returns
`None`, `parse_normal_key` returns `None` and the key never becomes a
`KeyDownEvent`. The shell's `/` → search shortcut is therefore unreachable from
a driver: use the top bar's `Search` entry (`up`, then `enter`). The real key
works because the hardware sends the scan code.

## 6. `SendInput` is refused without an interactive desktop

From a PowerShell started by an agent/CI (no foreground desktop rights)
`SendInput` returns 0 for both the down and the up event — the keys are dropped
by the OS, not by the shell. This is the most likely reason "keyboard injection
was unreliable": a `SendInput`-based driver silently does nothing when another
window owns the foreground. `drive.ps1` defaults to `PostMessage(WM_KEYDOWN /
WM_KEYUP)` to the shell's own `HWND`, which needs no focus at all; `-KeyMode
sendinput` is kept for a real desktop and errors out with the Win32 error when
the input is refused.

## 7. There is no journal, so the `shell:*` lines are process stdout

On the box QA reads them from `journalctl --user -u hes-shell`. On Windows the
same lines are the shell's stdout: `drive.ps1` redirects stdout/stderr to
`logs/shell.log` / `logs/shell.err.log` and prints the new lines after each run.
Nothing else is needed; the lines themselves are platform-neutral (see
`artifacts/qa/v0.2/windows-local/shell-lines-lock.txt` for a complete locked→unlocked
sequence).

## 8. Gamepad: XInput through gilrs, unverified here

`spawn_pad` uses `gilrs` and maps XInput names (`Button::South/East/Start/Mode`,
`DPad*`) through `keymap::pad_command`. Nothing in that path is `cfg`-gated, and
gilrs' Windows backend is XInput, so a Windows pad should report the same buttons
as the Deck's — except the Deck's built-in pad arrives through gilrs' evdev
backend on the TV. The Guide button only reaches gilrs on Windows through
XInput's undocumented `XInputGetStateEx` (the repo already does this in
`apps/desktop/scripts/xinput-bridge.ps1`). No pad was attached to this machine,
so **the Windows gamepad path is untested**; D-pad repeat, the 500 ms Start/Guide
long press and B=Back are pure `hes_shell::keymap` code and covered by tests.

---

## Bugs these checks ran into (not Windows-specific, reported to the owners)

### A. A short OK on the home screen changes state without repainting

`on_key_up` (`main.rs`, the `enter` handler) calls `ok_key_up()` →
`apply_control_sounded(Control::Confirm)`, and nothing on that path calls
`cx.notify()`. The state changes, the frame stays the one before it until the
next key.

Repro on the VM or on Windows:

```
menu (m)      -> quick menu opens
enter         -> state becomes Settings
The screen still shows the quick menu.
escape        -> shell:sound name=back (proves the page really was Settings)
```

Evidence: `s0-quick-menu.png` after `m`, then `enter` and a screenshot shows the
same menu; the following `escape` logs `shell:sound name=back` and returns home.
Sending one harmless letter (`x` → `Control::Type`, a no-op outside search) makes
the Settings page appear — that is what `drive.ps1 -Repaint` does. Frames were
sampled every ~25 ms for 3 s after the `enter`: the window never repainted
(`presented-frame checksum` unchanged), while the escape probe proved the state
had changed.

The same path is the only way OK is resolved on `Page::Home` and
`Page::PosterWall`, so **any short OK there** (play a card, open the poster wall,
confirm the quick menu) is affected. Long-press OK is fine (the tick does
`cx.notify()`), and every other page's confirm is fine (`on_key` notifies).

### B. Long OK with the quick menu open acts on the home card behind it

`long_ok_fired` does not check `self.menu.is_some()`. With the menu open, holding
OK for 600 ms chimes `ok` and requests `GET /v1/items/<id>` for the card under
the (hidden) home focus.

Evidence: `drive.ps1 -Keys "enter:900"` with the menu open logged
`shell:sound name=ok` and nothing else; the menu itself has no long-press
meaning.

### C. The detail page is blocked by a wire-shape mismatch

`hes-client::detail::ItemDetail` expects the frozen `V0.2-WIRE §7.2` wrapper:

```json
{ "item": { …ItemRef… }, "seasons": [], "versions": [], "primary": {…} }
```

`hes-hub`'s `GET /v1/items/{id}` serializes the flat domain `Item` instead:

```json
{ "id": "c0709f4e-…", "kind": "movie", "title": "Amber Lantern", "offers": [ … ],
  "actions": ["play"], "artwork": {…}, "releaseYear": 2001, … }
```

There is no `item` key, so the shell's `serde` parse fails and the screen says
`No details for this item yet.` (`w2-detail-longpress.png`, bottom-left) — while
the hub answered 200. `hes_proto::ItemDetail` is still `serde_json::Value`, so
neither side gets a compile error. Whichever slice owns the fix, the shape in
`V0.2-WIRE §7.2` is the contract.

Long-press OK itself behaves: `enter:750` logs `shell:sound name=ok` and **no**
`shell:action_sent` (`shell-lines-home.txt`), i.e. W2's long-press half still passes.

## What was verified with the tool

See `artifacts/qa/v0.2/windows-local/README.md` for the screenshot index. In
short, on `origin/dev` `684eb83`:

- **Lock screen**: empty frame, two digits typed, wrong PIN (`401`, red
  `That PIN was not right. Try again.`, dots cleared, focus back on `1`), five
  wrong PINs → `429` cooldown (`Too many tries. Try again in 0:30.`, pad dimmed,
  weak focus), then the right PIN after the cooldown → `shell:lock
  state=unlocked` and home. Between `locked` and `unlocked`: 40 log lines, **0**
  `shell:focus`, **0** `shell:action_sent` (K4).
- **Poster wall**: `viewAll` on the `all` row opens the 6-column wall with all 8
  items, focus on the first poster, focus walks, `Back` returns to the row.
- **Detail page**: blocked by gap C above (long-press half passes).
- **`PAGE_FADE`**: settles to full opacity and stays there — the old "stuck at
  45 %" freeze does not reproduce on this build. A *partially* faded frame was
  never captured: sampling the presented frame ~4×/100 ms from 48 ms after the
  page change, the very first readable frame was already ≥ 99 % of the settled
  one. So on Windows the 340 ms fade / 16 px rise is not observable; worth a look
  from the shell/gpui side, but nothing is left half-faded.
- **Top bar right edge**: not clipped — see gap 4 for why it looked clipped
  before.
