# The shell on Windows: what does not work, and what it would take

Windows is a **development host** for `hes-shell`, not a target: the product runs
on the Linux TV box (kiosk, Wayland/KWin, mpv). This page is the factual
catalogue of the places where the shell or the hub behaves differently on
Windows, what evidence there is for each, and which of them are only annoying on
a dev box as opposed to real product gaps.

Tooling for driving the shell here: [`apps/shell/scripts/windows/`](../../apps/shell/scripts/windows/README.md).
Screenshots from the checks below: `artifacts/qa/v0.2/windows-local/` (local
Windows checks, **not** VM acceptance evidence).

What the checks ran against: `origin/dev` `b45cad2` (the current tip; the first
pass was on `684eb83`, whose results differed only where noted below), release
builds of `hes-shell` and `hes-hub`, Windows 11, AMD/NVIDIA GPU, display at
150 % scaling, en-US keyboard layout.

## Summary

| # | Gap | Evidence | Kind |
| --- | --- | --- | --- |
| 1 | Playback does not happen: the hub's player is a Unix-only module | hub log `WARN playback needs a unix host; ending the session`, `gap-play-500ms.png` / `gap-play-4s.png` | **product gap** |
| 2 | The transparent playback window cannot work | code reading (the playing state is not observable, see 1) | **product gap** |
| 3 | Sleep / Restart / Power off run `systemctl` | `gap-sleep-no-systemctl.png` | **product gap** |
| 4 | A 1600x900 logical window is 2400x1350 px at 150 %, larger than the desktop; a *screen* capture clips the top bar | `s0-home.png` vs the clipped capture in `docs` history | dev-only |
| 5 | `/` cannot be injected (key arrives as nothing) | `MapVirtualKeyW(VK_OEM_2, VK_TO_CHAR) == 0` | dev-only |
| 6 | `SendInput` is refused in a non-interactive session | `SendInput` returned 0 | dev-only |
| 7 | No journald: the `shell:*` lines are just process stdout | `drive.ps1` redirects them | dev-only |
| 8 | Gamepad is XInput (gilrs) only; not exercised here | code reading, no pad on the machine | product question |

Two shell bugs were found *by* these checks that are not Windows-specific; they
are in the last section because they block the same screens everywhere.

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
shell:action_sent item=145b277b-7738-49c3-87bb-d83d50ed63b4 t=1247  # OK on a movie card
hub.log: WARN playback needs a unix host; ending the session session=ses_1dfaa4867b54
```

Nothing happens on screen: `gap-play-500ms.png` and `gap-play-4s.png` are the home
screen with the focus still on the card, and there is **no error screen and no
notice** — the hub accepted the plan and ended the session a moment later. (On the
older `684eb83` base a capture at 1.5 s did catch the shell's playing state: the
window painted nothing — black, no picture, no control bar — and then went back
to home. On `b45cad2` that state is too short to observe.)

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

This is code reading: the playing state is too short on `b45cad2` to hold a
window open and look at (gap 1), and on `684eb83` the one frame that was caught
showed black rather than the desktop. If a Windows build mattered, the decision
is *how* the shell and the player share the screen at all — the Linux answer
(transparent shell over an external mpv window) does not port.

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

### C. (fixed) The detail page was blocked by a wire-shape mismatch

On `684eb83` the detail page could not open: `hes-client::detail::ItemDetail`
expected the frozen `V0.2-WIRE §7.2` wrapper `{ item, seasons?, versions?,
primary? }` while `hes-hub`'s `GET /v1/items/{id}` serialized the flat domain
`Item` (`id/kind/title/offers/actions/artwork/releaseYear/…`), and
`hes_proto::ItemDetail` was still `serde_json::Value`, so neither side failed to
compile. The shell showed `No details for this item yet.` while the hub answered
200.

**Fixed on `375c6f0` (GTV chunk 2):** `hes_proto::ItemDetail` is now the frozen
struct and the hub answers the wrapper shape. On `b45cad2` the long press opens
the page: `w2-detail-longpress.png` shows the poster, `Amber Lantern`, `Movie`,
the focused `Play` button and the track-choice hint, and no notice.

Long-press OK itself behaves: `enter:750` logs `shell:sound name=ok` and **no**
`shell:action_sent` (`shell-lines-home.txt`), i.e. W2's long-press half passes.

## Observation: the lock-screen cooldown runs slow when the shell is busy

Not Windows-specific either — the drive loop just makes it easy to measure. After
five wrong PINs the hub answers `429 { retryAfterMs: 30000 }`; the shell counts
that down in `spawn_wake_up` by calling `screen.tick(33)` once per loop iteration
instead of measuring elapsed time, so the countdown is only as accurate as the
loop's pacing. Measured here on `b45cad2`: `429` at `t=24.4 s`, and at `t=63.6 s`
(39 s later) the shell was **still** in cooldown — the four digits and the OK of
the next unlock attempt all sounded `edge` and did nothing (`shell-lines-lock.txt`).
The hub's own 30 s window had already passed by then, so a user is refused keys
longer than the screen's text promises.

## What was verified with the tool

See `artifacts/qa/v0.2/windows-local/README.md` for the screenshot index. Every
shot and log there was re-taken on `origin/dev` `b45cad2` (recheck after the
F-33/F-34 copy and dialog changes and the detail-page hub work). In short:

- **Lock screen**: empty frame, two digits typed, wrong PIN (`401`, red
  `That PIN was not right. Try again.`, dots cleared, focus back on `1`), five
  wrong PINs → `429` cooldown (`Too many tries. Try again in 0:30.`, pad dimmed,
  weak focus), then the right PIN after the cooldown → `shell:lock
  state=unlocked` and home. Between `locked` and `unlocked`: 49 log lines, **0**
  `shell:focus`, **0** `shell:action_sent` (K4).
- **Poster wall**: `viewAll` on the `all` row opens the 6-column wall with all 8
  items, focus on the first poster, focus walks, `Back` returns to the row.
- **Detail page**: opens now — `w2-detail-longpress.png` (poster, title, `Movie`,
  focused `Play`, track-choice hint; no notice). On `684eb83` it was blocked by
  the wire-shape mismatch, bug C.
- **Playback**: OK on a card does nothing visible, see gap 1.
- **`PAGE_FADE`**: settles to full opacity and stays there — the old "stuck at
  45 %" freeze does not reproduce on this build. A *partially* faded frame was
  never captured: sampling the presented frame ~4×/100 ms from 48 ms after the
  page change, the very first readable frame was already ≥ 99 % of the settled
  one. So on Windows the 340 ms fade / 16 px rise is not observable; worth a look
  from the shell/gpui side, but nothing is left half-faded.
- **Top bar right edge**: not clipped — see gap 4 for why it looked clipped
  before.
