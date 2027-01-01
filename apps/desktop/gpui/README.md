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
  `../.cache/steam-artwork.json`) and cached in `gpui/.cache/img/`, then drawn from local files.
- Focus moves with arrow keys or a gamepad (`gilrs`): row-to-row navigation, row scrolling,
  selection on cards, native fullscreen on start.

## What is intentionally missing

- IPTV cannot add or refresh subscriptions and the guide; both stay in the Electron app
  (`%APPDATA%/Relay TV/iptv.db`), which the Rust app reads.
- IPTV has no on-screen channel drawer / fullscreen video mode, no favourites, no search
  and no catch-up.
- Gaming's Library grid shows the first 18 uninstalled games (1x covers) rather than the whole
  library, and images are downloaded up front at startup rather than lazily.
- No gamepad key repeat on A/B, no Overlay or Start-button app switching yet.
- No text shadows (`GPUI` has no `text-shadow`); titles rely on the gradient scrim.
- Selection uses a 2px dashed border on the card itself, not the CSS `outline` with 4px offset.
- No play orb, no hover scale animation, no smooth scroll.
- The mosaic background is a baked PNG (`scripts/bake-mosaic.cjs` screenshots the existing
  CSS mosaic through Electron), not a re-creation in GPUI.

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
`Q` / `E` (or `PageUp` / `PageDown`, gamepad `LB` / `RB`) switch tabs, `F` toggles native fullscreen.

## Pages

- **Home**: Continue watching, Recommended, Steam library (5 installed + Big Picture), Inputs.
- **Watching**: page heading with totals, Continue watching and Recommended rows.
- **Gaming**: Installed posters (5 columns) and Library (6 columns, uninstalled games).
- **IPTV**: group column, channel list with logos and `now / next` guide rows, and a player
  stage that tunes the focused channel with `A` / Enter.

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
- `src/iptv.rs` — reads playlists/channels/EPG from the Electron `iptv.db`
- `src/player.rs` — ffmpeg decode pipeline (video frames + PCM audio) for live TV
- `src/sound.rs` — cpal mixer: key tones and TV audio share one output stream
- `src/theme.rs` — colours, fonts and type scale
- `assets/mosaic.png`, `assets/fonts/*.ttf` — baked background and pixel fonts




