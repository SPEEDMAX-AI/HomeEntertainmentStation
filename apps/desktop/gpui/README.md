# Relay TV — GPUI spike

Experimental desktop shell for Relay TV written in Rust with [GPUI](https://gpui.rs) 0.3.
It lives next to the Electron prototype in `../` and does not replace it.

## What this spike proves

- The Speed TV look can be reproduced in GPUI: Doto / Silkscreen pixel fonts, baked mosaic
  background, top bar with nav + clock + FULLSCREEN / source pills, Continue watching,
  Recommended, Steam library (2:3 posters + Big Picture card), Inputs row, status strip.
- Real data is fetched natively, no Node backend needed:
  - Watching: probes the Launcher API on `127.0.0.1:8788` / `8787` (`/v1/health`), recreates a
    missing `adb forward` if needed, then paginates `/v1/watching`.
  - Steam: parses `libraryfolders.vdf` and every `appmanifest_*.acf` under the Steam libraries.
- Artwork is downloaded with `ureq` (Steam library covers + header fallback from
  `../.cache/steam-artwork.json`) and cached in `.cache/img/` next to the crate, then drawn from local files.
- Focus moves with arrow keys or a gamepad (`gilrs`): row-to-row navigation, row scrolling,
  selection on cards, native fullscreen on start. A mouse works the same way: hovering a card,
  tab or list row moves the focus there, a left click opens it like `A` / Enter, and the wheel
  scrolls horizontal strips sideways while stepping grids and lists up and down.

## What is intentionally missing

- IPTV subscriptions: `SOURCES` switches, adds, renames and deletes them. Adding or re-pointing
  a source fetches just that playlist (`iptv_refresh::refresh_one`); refreshing every source and
  the guide stays in the Electron app and in the `iptv-refresh` binary. The form has a name and
  a playlist URL (no EPG URL field) and takes text from a keyboard - there is no on-screen
  keyboard, so a remote alone cannot add a source.
- IPTV has no catch-up.
- Gaming's Library grid shows the first 18 uninstalled games (1x covers) rather than the whole
  library, and images are downloaded up front at startup rather than lazily.
- No gamepad key repeat on A/B, no Overlay or Start-button app switching yet.
- No text shadows (`GPUI` has no `text-shadow`); titles rely on the gradient scrim.
- Selection uses a 2px dashed border on the card itself, not the CSS `outline` with 4px offset.
- No play orb, no hover scale animation, no smooth scroll.
- The mosaic background is a baked PNG (`scripts/bake-mosaic.cjs` screenshots the existing
  CSS mosaic through Electron), not a re-creation in GPUI.

## Layout

The shell is authored in a 1440-tall design space that is scaled to the live viewport. Design
width follows the viewport aspect ratio, so a 16:9 TV keeps the original 2560x1440 grid and a
narrower screen drops content into fewer, proportionally sized cards instead of overflowing.
Card sizes come from the usable width: 3 / 6 / 5 cards across the strips, 6 / 5 / 6 columns in
the Steam row and Gaming grids, and the IPTV columns split the same width.

Viewports narrower than 1920 physical pixels (the Arch VM kiosk screen is 1817x1251) switch to
the **compact** tier: the shell lays out 900 design pixels tall (1.6x zoom) and shows 2 / 3 / 3
cards across the strips and 4 / 4 / 5 columns in the grids, so text and cards stay readable on
a small display. Above that the 16:9 4K/1080p layout is unchanged.

For checking a layout on a desktop screen:

```powershell
$env:RELAY_UI_TIER = 'compact'        # or 'regular'; unset/auto follows the physical width
$env:RELAY_WINDOWED = '1'             # keep the window instead of going fullscreen
$env:RELAY_WINDOW_SIZE = '1200x825'   # 1817x1251 aspect, compact tier at 100% scaling
cargo run
```

`cargo test` covers the layout maths: the 16:9 reference grid, the kiosk viewport, the tier
switch and a sweep of viewports where every row must fit the content width exactly.

## Run

```powershell
cd gpui
cargo run --release
```

The app fetches Launcher + Steam data itself; the Node backend is not required.

IPTV needs `ffmpeg` on `PATH` (or in a WinGet package folder). Each tuned channel runs two
ffmpeg children: one pipes raw BGRA frames that the stage paints as GPUI images, one pipes
PCM into the same cpal mixer the key sounds use. The channel list, EPG and logos come from
`%APPDATA%/Relay TV/iptv.db`, so the Electron app must have been opened once to store a
subscription.

Controls: arrow keys (or D-Pad / left stick) move, `Enter` / `A` open, `Esc` / `B` back,
`Q` / `E` (or `PageUp` / `PageDown`, gamepad `LB` / `RB`) switch tabs, `F` toggles native fullscreen
(on the IPTV page it toggles video fullscreen instead, see below),
`Ctrl+P` (or gamepad `Start`, or the top bar's `POWER` pill) opens the power menu.
Mouse: hover to select, click to open (cards, top tabs, FULLSCREEN, IPTV groups and channels),
wheel to scroll a strip sideways or step through lists and grids.

## IPTV fullscreen

The player stage has the same in-app fullscreen as the Electron shell. `F`, `Ok` / `A` on the stage
row (Right from the channel column) or a click on the video fills the window with the live picture:
top bar and both columns step aside and the channel overlay shows the name, the current programme
with a progress bar and the next one. `Ok` / `A` opens the channel drawer over the picture (D-pad
moves, `Left` / `Right` change group, `Ok` zaps and closes it); `Back` closes the drawer and then
leaves fullscreen. The drawer and the overlay time out after 5 s of idle, like the web shell.

## Foreground and off-stage

The kiosk session runs `relay-tv-focus.py` (see `../vm/guest/`), which publishes the focused
window to `$XDG_RUNTIME_DIR/relay-tv-focus` (`own=1` while the shell is in front, `own=0` when
Steam, a game or the Android TV emulator is). The shell polls that file four times a second:

- `own=0`: gamepad input is dropped (the pad belongs to whatever is in front) and the idle lock
  is paused; the shell UI shrinks to 42% of the viewport and fades out while the mosaic
  background stays put. `own=1` plays it back in.
- Launching a Steam game / Big Picture / Android card starts the same exit right away, so the
  UI is off screen before the other window maps; if nothing takes the foreground within 3 s the
  shell comes back by itself.

On Windows (or anywhere without the supervisor) the file is missing and the shell always counts
as being in front; `RELAY_FOCUS_FILE` points the check at another path for testing. The window
advertises `WM_CLASS` `relay-tv-gpui` and `_NET_WM_NAME` `Relay TV` so the supervisor and KWin
rules can recognise it.

Steam is launched with `steam <uri>` on Linux (and `steam.exe` on Windows); `STEAM_PATH` still
overrides the executable.

## Power menu

PS5-style, on top of whatever is on screen (lock screen included): **lock**, **restart**, **power off**.
`Ctrl+P`, the gamepad `Start` button, the lock screen's `POWER` key and the top bar's `POWER` pill all
open it. Restart and power off ask once (`CANCEL` starts focused), then run
`sudo -n /usr/local/libexec/tvui-reboot` or `sudo -n /usr/local/libexec/tvui-poweroff` on a background
thread and show `RESTARTING…` / `POWERING OFF…`; the helpers return at once and the machine goes down
right after. Lock goes straight to `lock_now()`.

## Lock screen

The shell locks itself after 10 minutes without any input (`RELAY_LOCK_IDLE_SECS`, `0` disables it)
and blanks the screen after 30 (`RELAY_SCREEN_OFF_SECS`): the kiosk session cannot turn the panel
on itself, so the blank is a black GPUI layer that any key or button wakes back to the lock screen.
`Ctrl+L` locks immediately and `kill -USR1 <pid>` does the same from outside (the handler only raises
a flag; the frame loop does the locking). `RELAY_LOCK_ON_START=1` starts the shell already locked, so
a kiosk session opens on the login screen instead of Home; the guest session script sets it.

The lock screen shows the clock, date, `LOCKED` and the session user (`$USER`), a masked password
field and an on-screen keyboard. Typing on a physical keyboard fills the field directly (`Enter`
unlocks, `Backspace` deletes, `Esc` clears); the gamepad drives the on-screen keyboard (D-pad moves,
`A` types, `B` deletes, `LB` toggles shift, `RB` switches to the symbol page) and mouse clicks work
too. While locked every key and button belongs to the lock screen, so nothing underneath moves, and
locking stops live TV playback.

Passwords are checked by the setuid PAM helper `/usr/local/libexec/tvui-lock-auth`
(`RELAY_LOCK_AUTH` overrides the path) on a background thread: the username and password go in on
stdin as two lines, never in argv, and the exit code decides (0 unlock, 1 wrong password, 3 account
locked by `pam_faillock`, 2 error). The UI shows `VERIFYING…` while the PAM stack answers, then
clears the field and shows the result.

## Pages

- **Home**: Continue watching, Recommended, Steam library (one row: up to 5 installed + Big Picture; 3 in the compact tier), Inputs.
- **Watching**: page heading with totals, Continue watching and Recommended rows.
- **Gaming**: Installed posters (5 columns) and Library (6 columns, uninstalled games).
- **IPTV**: one sidebar column with two levels — the group list (all channels, favourites, then
  the playlist's own groups) and, once a group is picked, its channel list with logos and
  `now / next` guide rows; next to it a player stage that fills the workspace, with the
  controls row (fullscreen / favourite / hide sidebar / retry / sources) under the picture.

Sidebar keys: `Left` / `B` folds the channel list back to the group list, `/` opens the search
box (typing filters the list, `Esc` clears), `S` opens the subscription manager, `H` folds the
sidebar away, `M` stars or unstars the focused channel (written to `channels.favorite`, so the
Electron UI shows the same stars), `R` re-tunes the channel. `A` / Enter on a group opens it;
on a channel it tunes; on the stage row it enters video fullscreen; on the controls row it
presses that button.

Subscription manager (`S` / `SOURCES`): the list switches the library on `A`; `Down` past the
last source moves onto the chips `ADD SOURCE` / `EDIT SOURCE` / `DELETE SOURCE`. Adding or
editing opens a form with NAME and PLAYLIST URL - `A` starts and stops typing, `B` leaves the
field and then the form, `SAVE SOURCE` writes the `playlists` row and fetches it before the
library switches over. Deleting asks for a second `A` on `CONFIRM DELETE` and drops the
subscription with its channels and guide, the same four tables `deletePlaylist` clears.

`A` / Enter launches the focused item: Android items go through `adb shell am start`
with the Launcher's Deep Link / Intent (same normalisation the Node server used), Steam
items call `steam://rungameid/<appid>`, and the Big Picture card opens `steam://open/bigpicture`.
Uninstalled library entries only report "NOT INSTALLED".

## Motion

- Focused cards pop outward with a GPUI spring (`SpringAnimation`) and fade in a white dashed ring + drop shadow.
- Row scrolling uses a spring so the content glides between rows instead of jumping.
- Switching tabs slides and fades the content page (direction follows the tab move).
- The active tab dot pulses.

## Re-bake the background

```powershell
npx electron gpui/scripts/bake-mosaic.cjs
```

This renders `http://127.0.0.1:4173/` with `.shell` hidden and writes `assets/mosaic.png`.

## Files

- `src/main.rs` — window, layout, focus model, gamepad thread, rendering
- `src/model.rs` — `/api/watching` + `/api/games` fetch, artwork cache
- `src/iptv.rs` — reads playlists/channels/EPG from the Electron `iptv.db`, stars channels and
  writes subscription rows
- `src/iptv_refresh.rs` — pure-Rust M3U + XMLTV refresh of that database (`refresh` for every
  source, `refresh_one` for a single one); also built as the `iptv-refresh` binary
- `src/player.rs` — ffmpeg decode pipeline (video frames + PCM audio) for live TV
- `src/sound.rs` — cpal mixer: key tones and TV audio share one output stream
- `src/theme.rs` — colours, fonts and type scale
- `assets/mosaic.png`, `assets/fonts/*.ttf` — baked background and pixel fonts




