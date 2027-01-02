# Driving `hes-shell` on a Windows dev box

This is the **local Windows check tool**, not acceptance evidence. The Arch VM
(`apps/desktop/scripts/vm/`, QA's `qa/v02/`) stays the source of truth for what
the TV box does; these scripts only exist so the shell can be run, driven and
looked at on a Windows host without hand-made screenshots and ydotool envy.

The gap catalogue (what does *not* work on Windows and why) lives in
[`docs/desktop/windows-shell.md`](../../../../docs/desktop/windows-shell.md).

## What one command does

`drive.ps1` runs the whole loop:

1. **local hub** on a free port (never 8787) with its own `hub.toml`, temp data
dir and cache — `apps/hub/target/release/hes-hub.exe --config …`;
2. **the shell**, windowed (`RELAY_WINDOWED=1`), pointed at that hub
(`RELAY_HUB`), stdout/stderr captured to `logs/shell.log` and
`logs/shell.err.log`;
3. **a key sequence** addressed to the shell's own window handle;
4. **a screenshot of the shell's own window** — `PrintWindow(hwnd,
PW_RENDERFULLCONTENT)` with a guarded screen-copy fallback, so a window covering
the shell cannot end up in the image (it reports the coverer instead);
5. **the `shell:*` log lines** the run produced (`shell:first_frame`,
`shell:focus`, `shell:lock`, `shell:sound`, `shell:action_sent`, …) — on Windows
`stdout` goes to a file, there is no journald to read them from.

```powershell
# from the repository root, in Windows PowerShell 5.1
scripts/windows/drive.ps1 -Keys "down,enter" -Shot out.png
```

That starts the hub and the shell, sends Down then Enter, writes `out.png` (the
shell window only), prints the log lines, and stops both processes again.

## Requirements

- Windows PowerShell 5.1 (`powershell.exe`) — the script embeds C# 5 for
  `Add-Type`, so PowerShell 7 is not required.
- Release binaries: `cargo build --release` in `apps/shell` and
  `cargo build --release -p hes-hub` in `apps/hub` (the script prefers
  `target/release`, falls back to `target/debug`, and `-ShellExe` / `-HubExe`
  override it).
- Nothing else. No admin, no absolute paths, no credentials: the workspace lives
  under `%TEMP%\hes-shell-win\<profile>` and `-WorkDir` moves it.

## `drive.ps1`

| Argument | Meaning |
| --- | --- |
| `-Keys "down,enter"` | Comma/space separated tokens, see below. |
| `-Shot out.png` | PNG of the shell window. Relative paths resolve against the current directory. |
| `-Profile name` | Named workspace under `%TEMP%\hes-shell-win\` (default `default`): `hub.toml`, `data/`, `logs/`, `state.json`. |
| `-Keep` | Leave hub + shell running; the next call with the same `-Profile` reuses them. |
| `-Stop` | Stop the profile's hub and shell and exit. |
| `-Fresh` | Wipe the profile's data dir (fresh hub database) before starting. |
| `-MediaDir <dir>` | Add `<dir>` as the hub's `folder` source (`library_kind = "movie"`) in `hub.toml`. Only applies when a new hub is started. |
| `-Pin 1234` | `PUT /v1/lock/pin` + `PUT /v1/lock {enabled:true}`, then restart hub and shell so the shell comes up on the **lock screen**. |
| `-RestartShell` | Restart the shell even if one is already up. |
| `-WithSound` | Leave key sounds on (default sets `HES_SOUND=0`: no beeps **and no `shell:sound` lines**). |
| `-WindowSize 1600x900` | Resize the shell's client area to that many *physical* pixels and centre it. See the DPI note below. |
| `-Repaint` | Send one no-op printable key (`x`) after the sequence. Needed after a short **OK / Enter** on the home screen — see the shell bug in `docs/desktop/windows-shell.md`. |
| `-NoActivate` | Do not raise the shell window before a capture. |
| `-KeyMode post` (`sendinput`) | `post` (default) = `WM_KEYDOWN`/`WM_KEYUP` straight to the window. `sendinput` = real OS input; it fails in a non-interactive session, and reports that instead of pretending. |
| `-KeyDelayMs`, `-KeyHoldMs`, `-SettleMs` | Gap between keys (140), how long a key is held (40), and how long to wait before the screenshot (420). |
| `-Log out.txt` | Copy the shell's log to `out.txt` as well as printing the new lines. |
| `-Quiet` | Only errors. |

### Key tokens

`up` `down` `left` `right` `enter`/`ok` `escape`/`esc`/`back` `backspace` `tab`
`space` `menu` (the Apps/Menu key) `home` `delete` `search`, any single digit or
letter, `/`. Plus two modifiers:

- `enter:750` — hold the key that many milliseconds (long-press OK is 600 ms).
- `wait:500` — sleep between keys.

`/` does **not** work on Windows: `MapVirtualKeyW(VK_OEM_2, VK_TO_CHAR)` returns 0
here, so GPUI's `parse_normal_key` drops the key before the shell sees it. Reach
the search page with `up` (focus lands on the top-bar `Search` entry) then
`enter`.

`menu` is `VK_APPS`; GPUI reports it as `menu`, which the shell accepts.

### Logs

`logs/shell.log` is the shell's stdout (the `shell:*` lines, flushed per line) and
`logs/shell.err.log` its stderr. `logs/hub.log` / `logs/hub.err.log` are the
hub's. Every run prints the new `shell:*` lines since its own start and the two
paths.

## `new-fixtures.ps1`

Makes the tiny library the home rows and the poster wall need — `movies/<Title>
(Year)/<Title> (Year).mp4` plus a drawn `poster.png`, 8 films, no ffmpeg:

```powershell
scripts/windows/new-fixtures.ps1 -Dir "$env:TEMP\hes-win-fixtures\media"
```

The `.mp4` files are 4 KiB stubs: the `folder` connector indexes by name and
file fingerprint, which is all the poster wall, the detail page and the focus
walk need. Nothing here plays (see the gap catalogue).

## Windows dev smoke: home → settings → lock screen

What was actually run to check the shell on Windows (the screenshots are in
`artifacts/qa/v0.2/windows-local/`, marked there as local Windows checks):

```powershell
# once
cd apps/shell; cargo build --release
cd ..\hub; cargo build --release -p hes-hub
cd ..\..\..\HomeEntertainmentStation     # repo root
scripts/windows/new-fixtures.ps1 -Dir "$env:TEMP\hes-win-fixtures\media"

# --- home, quick menu, settings ---
scripts/windows/drive.ps1 -Profile smoke -Fresh `
    -MediaDir "$env:TEMP\hes-win-fixtures\media" -SettleMs 1200 `
    -Shot artifacts/qa/v0.2/windows-local/s0-home.png -Keep
scripts/windows/drive.ps1 -Profile smoke -Keys "m" `
    -Shot artifacts/qa/v0.2/windows-local/s0-quick-menu.png -Keep
scripts/windows/drive.ps1 -Profile smoke -Keys "enter" -Repaint `
    -Shot artifacts/qa/v0.2/windows-local/s0-settings.png -Keep
scripts/windows/drive.ps1 -Profile smoke -Keys "escape" `
    -Shot artifacts/qa/v0.2/windows-local/s0-home-again.png -Keep
scripts/windows/drive.ps1 -Profile smoke -Stop

# --- lock screen (empty / typed / wrong PIN / cooldown / unlock) ---
scripts/windows/drive.ps1 -Profile lock -Fresh -Pin 1234 -WithSound `
    -SettleMs 1000 -Shot artifacts/qa/v0.2/windows-local/k0-lock-empty.png -Keep
scripts/windows/drive.ps1 -Profile lock -Keys "1,2" `
    -Shot artifacts/qa/v0.2/windows-local/k1-lock-typed.png -Keep
# on the lock screen Enter presses the *focused* key: after 0000 the focus is on
# `0`, one Right puts it on `OK`, Enter submits.
scripts/windows/drive.ps1 -Profile lock -Keys "0,0,0,0,right,enter" -KeyDelayMs 200 `
    -Shot artifacts/qa/v0.2/windows-local/k2-lock-wrong.png -Keep
scripts/windows/drive.ps1 -Profile lock -KeyDelayMs 180 `
    -Keys "0,0,0,0,right,enter,0,0,0,0,right,enter,0,0,0,0,right,enter,0,0,0,0,right,enter" `
    -SettleMs 700 -Shot artifacts/qa/v0.2/windows-local/k3-lock-cooldown.png -Keep
# wait out the 30 s cooldown, then the right PIN:
# after 1234 the focus is on `4`; Down x3 (3 -> 6 -> 9 -> 11) reaches OK.
Start-Sleep 32
scripts/windows/drive.ps1 -Profile lock -Keys "1,2,3,4,down,down,down,enter" -KeyDelayMs 220 `
    -SettleMs 1200 -Shot artifacts/qa/v0.2/windows-local/k4-unlocked-home.png -Keep
scripts/windows/drive.ps1 -Profile lock -Stop
```

## Things that bite on Windows

These are properties of the machine, not of the script; they are all also in
`docs/desktop/windows-shell.md`.

- **A 150 % display turns the shell's 1600x900 logical window into 2400x1350
  pixels.** On a 2560x1440 desktop that is fine to look at with this tool (the
  capture is the window's own pixels) but the window hangs off the screen, and a
  *screen* screenshot clips the right edge of the top bar. `-WindowSize 1600x900`
  resizes the client area to 1600x900 physical pixels; the shell recomputes its
  UI scale from the viewport, so the design canvas stays 1920x1080 units and
  everything fits. `drive.ps1` prints whether the window hangs off the monitor.
- **`SendInput` can be refused.** In a non-interactive PowerShell (no desktop
  focus, e.g. an agent's shell) `SendInput` returns 0 — the keys never arrive,
  which is why `post` mode is the default: `PostMessage` goes to the shell's
  window handle and does not care what has the focus. `-KeyMode sendinput` still
  exists for a real desktop and reports the Win32 error when it is refused.
- **A window launched from a hidden console starts minimised.** The script calls
  `ShowWindow(SW_RESTORE)` and waits for the window to be visible before it keys
  or captures.
- **A shell that was started against a dead hub keeps pointing at the old port.**
  When the script has to start a new hub (old one gone, or `-Fresh`/`-Pin`) it
  stops the old shell too and starts a new one against the new port.
