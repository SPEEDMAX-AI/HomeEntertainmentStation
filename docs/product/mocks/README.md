# Design mocks - the React app is the source

> **Status (after #1c).** The hand-written HTML frame set is retired. `app/` is the design source: one data fixture per frame in `app/src/fixtures/<frame>.js`, shared components and family views in `app/src/`, CSS in `mock.css` + per-family sheets. The 67 PNGs moved to `baseline/` and are the golden regression baseline: `cd app && node scripts/export.mjs` renders every fixture and compares it against `baseline/<frame>.png`, printing one line per frame (67 of 67 identical). Open a frame with `npm run dev` and `?frame=<id>`. References to `*.html` frames in the historical notes and `DEMAND-*.md` files below are records of the retired set; the equivalent today is the fixture id and `baseline/<frame>.png`.

1920×1080 frames for a 10-foot remote UI. Open `app/` in a browser for the gallery, or any screen file on its own. Screenshots of each frame sit next to it as `.png`.

A frame file is a fixed 1920×1080 canvas (`html, body` are 1920px wide with `overflow: hidden`), so a browser window smaller than the TV shows only the top-left slice and cuts the bottom strip — the screen name — off. The gallery's `实时 HTML` links therefore open `app/?f=<frame>.html`, which loads the frame in an iframe and scales it to fit the window; the frame files themselves are untouched, which is what keeps the 1920×1080 PNG renders identical. Opening a frame file directly is still fine at 1920×1080 or with the browser zoomed out to ≤ 67 %.

The strip along the bottom edge of each frame is a review annotation, not UI, and the light pill tags (`Focus`, `Plugin tab`, …) are spec marks; both are drawn from design-system tokens, not from a colour of their own.

## Visual layer: the Speed Design System

`mock.css` starts with `@import url('../../../apps/web-launcher-mock/design-system/speed.css')`. Colours, type, radius, the wallpaper, the fonts and the focus mark all come from that one file, vendored here from the design package:

```
apps/web-launcher-mock/design-system/
  speed.css          tokens + primitives (the single source of truth)
  tokens.json        the same tokens in W3C form, for Figma
  tokens-studio.json Tokens Studio flavour
  fonts/             Instrument Sans, Doto, Libre Caslon Condensed + OFL licences
  assets/wallpapers/ wallpaper-mosaic.png (v0.2 factory default), -crop.jpg, -cobalt, -light
```

`mock.css` adds only what the frames need on top of that: layout, TV-scale type sizes, and the two annotations above. One deviation is marked in the file: `--wallpaper` in `speed.css` is a URL relative to that sheet, and these pages are opened straight from disk, so `mock.css` points `--frame-wallpaper` at the same file from here.

**Focus** is the design system's four-corner dot-matrix half-bracket: `bk bk-lg` (32 px arms) on a card, panel or dialog, the smaller `bk` (15 px arms) on a button or a choice. One focus per screen. A card that can be reached but not run keeps the same mark smaller and at 45 % (`--focus_weak_alpha`) — the design system has no weak focus, so that rule is ours. **Accent** (`#C7102C`) means “this is it”: the active search entry, the selected option, playback progress. The non-focusable network status in the top bar is a green `ok-dot` with `Online`, and turns a `--status-err-ink` dot with `Offline` when the hub is away.

**Titles** - Doto is for three things only (visual design review 2027-01-01, P0-5): the wordmark (`STATION`, 34 px), the clock (26 px) and at most **one hero** per screen (the item detail title, the now-playing name). **Row heads are quiet type**: `Instrument Sans` 500, sentence case, 28 px, `--ink`, with the row's count at >= 20 px in `--ink-2`. The earlier rule put every row head in uppercase Doto as 'the one or two loud moments a screen gets'; that was written for a one-row page, and with 3-4 rows it made the accent the voice of every screen. Card titles, page titles, dialog titles and group headings stay `Instrument Sans` 500 in natural case, values and body copy the narrow serif; uppercase *serif* titles stay retired. The 27 frames with a row head or widget were re-rendered in the same commit, so their PNGs carry the new rule. **Still open from the same review, deferred to v0.3:** B progress bars off the accent colour, C open list rows (no strip fill), D type floors and deleting `.screen.dense`, E the `--ink-3` / `--panel` / `.switch.on` tokens and the missing red `!` on lock `102`.

## What the frames follow from the v0.1 shell

These match `apps/shell/crates/hes-shell` (model in `home.rs`, `focus.rs`, `appearance.rs`, `plugin_view.rs`) and the architect's decisions, not guesses:

- Top bar: brand wordmark, the enabled plugin tab(s), then the two named entries `Search` and `Settings` (same icon + label shape, 26 px apart), then the non-focusable network status and clock. **`Settings` in the top bar is an owner decision (2027-01-01)** — it supersedes the earlier v0.1 line that Settings lived only behind the Menu key: every settings page is now one D-pad Up + OK away instead of a button a viewer has to be told about. The PRD rule it has to respect is "settings are not on the **default** focus path": the default is still the first content card and its row, and the bar is only reached by an explicit Up (the same as `Search`). The Menu key still opens the quick menu. `FocusId::in_top_bar` has to cover `Settings` as well as `Tab` and `Search` (shell work, not done yet); the `Add content` card on 12.0·3 is still the other way in.
- A row heading carries the hub's `metaCount` to its right (`5`, `4`, `42`). `STALE` exists in the model but the v0.1 hub never sets it, so it is not drawn.
- `viewAll` cards: v0.1 emits no route and no card, so they were not drawn. **v0.2 turns them on and they route by row type** (V0.2-WIRE §7): `DISCOVERY` / the `All` row → the poster wall (`20`), `LIVE` → that group's channels (`51`), `FILES` → the folder contents (`91`). The live rows on `50` end with one (`All 5` / `All 4` / `All 42`); it is not a universal “everything goes to 51” entry.
- A plugin widget is its own strip, not a content row, and it carries its own dot-matrix row title (`REMINDERS`, 12.0·9) like the content rows do. WIRE §8 now agrees: one widget per row, `key = widget:<pluginId>`, `title = widget.title`. `home.rs` still builds the old aggregated `widgets` row until gpui dev catches up.
- Empty state copy is the hub's slot strings: `Add content` / `No movie folder is connected yet.`, with `Press OK to open Settings › Content sources.` on screen.
- Content sources (WIRE §11): `Add folder` on 12.0·7 is an entry row (full-strength focus) that opens the candidate page; candidates come from `GET /v1/source-candidates` and are drawn as names only — `name` is shown, `path` is only echoed back to `POST /v1/sources`. Adding returns to 12.0·7 with the new source listed; an empty candidate list is one line, `No folders to add yet.` Source rows on 12.0·7 show `displayName`, which the architect ruled is the folder's last segment, so both pages say `movies` / `family` rather than a root. Their subtitle is the hub's `state` + `itemCount`, but product dropped the state prefix: `42 items` or `Error` — `hes-shell`'s `source_subtitle()` still returns `On · 42 items` and needs to lose the `On` / `Off`. Focus on 12.0·7 starts on the first source row (the shell's `Page::Sources { focus: 0 }`), and `Add folder` sits last; OK on a row removes it at once, with no confirm. With zero sources the same page draws only `Add folder`, focused (`baseline/07-movie-folders-empty.png`) — that is where `Add content` on 12.0·3 lands.
- Offline (D2, `baseline/01-home-offline.png`): the cached snapshot draws read-only — every card dims, the confirm key does nothing, so the focused card takes the weak bracket, and the top bar's network status turns `Offline`. After 10 minutes without the hub the snapshot is dropped and the screen shows “backend not ready” instead.
- An error always carries an icon **and** text (design system rule): the red circled `!` next to the title on 12.0·6. Focus sits on `Back`, and the remote's Back key does the same, so the button is not the only way out.
- Wallpaper sits under titles and focus brackets. The frames veil it at 80–88 %, which is what the shell's adaptive scrim lands on for this bright collage (D10); the colour is the design system's `--scrim` colour.

## Confirmed by product

1. **Continue watching** keeps the thin progress bar on the card — no percentage, no “xx min left”.
2. A row heading's right side is **the number only** (`5`, `42`), the hub's `total`, not the number of cards drawn on screen.
3. **Empty state**: `Add content` is the action, the screen itself says `Press OK to open Settings › Content sources.`, and there is no second button.
4. **Game states**: the short badges stay `Not installed` / `Downloading 42%`; the downloading card keeps its bar; both non-runnable cards stay focusable but never promise an action (no “press OK to install”).
5. **Cannot play**: one generic sentence — title `Can’t play this file`, body says this box cannot play the file's format, the only action is `Back`. No missing-core / missing-BIOS wording, no transcoding.
6. **Content sources**: removing never deletes files and re-adding restores items and progress, and **removing asks no second confirm** — the focused source row is what OK removes. Every source row takes focus (full brackets), the page opens with focus on the first source, and `Add folder` is the last row. Both pages show **folder names only** (`movies`, `family`); the full path never goes on screen — it only travels back to `POST /v1/sources`. Each source row carries a second line from the hub: the item count (`42 items`) when the scan is fine, `Error` when it failed. **No `On` / `Off`**: v0.1 has no disabled-but-kept source — once a row is removed it leaves the list (the store keeps it `disabled`, `GET /v1/sources` no longer returns it), so no `Off` row is ever drawn. `Add folder` is an entry row, not a hint (WIRE §11): it opens a page listing the folders the hub can already see (`GET /v1/source-candidates`), names only, focus on the first, OK adds it and returns here with the new source listed. No input box, no keyboard, and v0.1 has no phone page. Folders the hub cannot see are not listed; an empty candidate list is one line (`No folders to add yet.`), no box and no button. With no source at all this page shows only `Add folder`, already focused — the empty-state wording belongs to 12.0·3.
7. **Appearance**: `Dark` (default) and `Light`; four built-in wallpapers plus `Your own image` (`Red` / `Cobalt` / `Pale` are mock labels, not product names; `Mosaic` is the v0.2 addition and the factory default, bytes copied from the old shell's `apps/desktop/gpui/assets/mosaic.png`); two built-in icon sets plus your own image, with the “source / content row / Settings entry, never app icons” line; `Restore defaults` stays. The frames themselves still sit on the crop sheet as an illustrative backdrop — a wallpaper is always behind titles and brackets.
8. **Plugin**: the sample is `Reminders` with `Friday · Movie night at 8:00`; with the plugin off the top bar has no tab. The widget strip carries its own row title (user, after the redesign lost it).
9. **Search**: movies and games share one list in v0.1; the `Movie` / `Game` kind labels stay.
10. **Network status**: the one non-focusable status turns offline (red dot + `Offline`) — drawn as a home top-bar variant, not a new screen and not a dialog.

Assumptions still ours: the film/game titles used as placeholder library content, and the `Reminders` sample data.

## Checklist for `apps/shell/crates/hes-shell/src/appearance.rs`

The dev side changed to the new design system is one file. Current values there are the provisional ones from the earlier mock; these are the replacements, taken from `design-system/speed.css` and `mock.css`.

| `Tokens` field | was | now |
| --- | --- | --- |
| `background` | `0x0b0d0e` | `0x0b0c0c` (`--bg`) |
| `surface` | `0x141819` | `0x131615` (`--surface`) |
| `surface_raised` | `0x16191b` | `0x141817` (`--dropdown-bg`) |
| `text_primary` | `0xf3f5f1` | `0xf2f1ec` (`--ink`) |
| `text_secondary` | `0xc8cfcc` | `0xb3b6b2` (`--ink-2`) |
| `text_muted` | `0xb7bebf` | `0x7e827f` (`--ink-3`) |
| `text_idle` | `0xaeb6b6` | `0xb3b6b2` (`--ink-2`; `.card.inert .title`) |
| `focus_ring` | `0xf0f0ec` | `0xf2f1ec` (`--bracket-ink`) |
| `focus_weak_alpha` | `0.45` | `0.45` (unchanged, architect's call) |
| `accent` | `0xed3038` | `0xc7102c` (`--accent`) |
| `success` | `0x3fb96b` | `0x7ad49b` (`--status-ok`) |
| `warning` | `0xe6a23c` | `0xe0a33a` (`--status-warn`) |
| `danger` | `0xe2504b` | `0xe0314b` (`--status-err`) |
| `info` | `0x4c9bee` | no design-system token; keep only if a badge needs it |
| `badge_background` | `0x0e1113` | `rgba(12, 13, 12, 0.78)` over the artwork, 10 px blur |
| `badge_text` | `0xeef2f1` | `0xf2f1ec` |
| `progress_track_alpha` | `0.28` | `0.28` (unchanged) |
| `card_radius` | `10.0` | `12.0` (`--r-card`) |
| `surface_radius` | `12.0` | `14.0` (rows, choices) |
| `dialog_radius` | `18.0` | `18.0` (`--r-panel`) |
| `ring_radius` / `ring_width` / `ring_offset` | `14` / `3` / `5` | replaced by the bracket geometry below |
| `card_shadow_alpha` | `0.45` | no shadow token in the design system; cards are flat on a bordered panel |
| `scrim_base_alpha` | `0.25` | `0.16` (`--scrim`); the adaptive scrim still decides the real value |
| — (new) | | `panel = rgba(16, 19, 18, 0.88)`, `panel_blur = 20`, `panel_border = rgba(255,255,255,0.13)`, `border = rgba(255,255,255,0.11)`, `border_strong = rgba(255,255,255,0.24)`, `input_bg = 0x0d0f0e`, `track_bg = rgba(255,255,255,0.09)`, `danger_ink = 0xf05268` |

| `metrics` | was | now |
| --- | --- | --- |
| `TOP_BAR_H` | `64.0` | `76.0`, with `TOP_BAR_TOP 44.0` and `TOP_BAR_INSET_X 88.0` |
| `BRAND_SIZE` | `34.0` | `34.0` (Doto, `.12em`, uppercase) — unchanged by the new design system |
| `CLOCK_SIZE` | `30.0` | `26.0` |
| `TAB_SIZE` / `TAB_H` / `TAB_RADIUS` | `22` / `52` / `10` | tabs are plain text with an accent dot under the active one; no chip, no radius |
| `ROW_TITLE_SIZE` | `24.0` | `26.0` dot-matrix (`--font-dot`, `.dot-txt`, uppercase, `0.08em`, weight 700; dense rows `23.0`), weight 500, `-0.025em` |
| `CARD_W` / `CARD_ART_H` / `CARD_GAP` | `300` / `156` / `40` | unchanged |
| `SCROLLER_PAD_TOP` / `_BOTTOM` | `40` / `34` | `30` / `18` (dense `16` / `18`) |
| `CARD_TITLE_SIZE` | `26.0` | `23.0` (dense `21.0`) |
| `CARD_SUB_SIZE` | `22.0` | `19.0` |
| `PROGRESS_H` / `PROGRESS_INSET` | `6` / `12` | `6` / `14` |
| `BADGE_SIZE` | `18.0` | `18.0` |
| `WIDGET_BODY_H` / `WIDGET_BODY_SIZE` | `78` / `30` | `84` / `30` (dense `70` / `26`); the widget strip carries its own dot-matrix row title |
| `EMPTY_TITLE_SIZE` / `EMPTY_BODY_SIZE` | `64` / `32` | unchanged |
| `PAGE_TITLE_SIZE` / `DIALOG_TITLE_SIZE` / `DIALOG_BODY_SIZE` | `52` / `56` / `32` | `52` / `54` / `32` |
| `KICKER_SIZE` | `24.0` | `20.0` |
| `HINT_SIZE` / `KIND_SIZE` | `22` / `18` | unchanged |
| `SCREEN_PAD_TOP` / `_X` / `_BOTTOM` | `22` / `72` / `60` | `148` (44 + 76 top bar) / `88` / `60`; settings pages without a top bar start at `88` |
| `FOCUS_SCALE` | `1.045` | `1.0` — the bracket carries focus, no scale |
| — (new) | | `BRACKET_ARM_LG 32`, `BRACKET_ARM 15`, `BRACKET_GRID_LG 8`, `BRACKET_GRID 5`, `BRACKET_DOT_LG 2.2`, `BRACKET_DOT 1.5`, `BRACKET_INSET_LG 12`, `BRACKET_INSET 8`, `ROW_META_SIZE 20`, `SEARCH_LABEL_SIZE 20` |

Fonts: titles and labels `Instrument Sans` (500 titles, 450 labels, natural case — no uppercase), body and values `Libre Caslon Condensed` (the public fallback for NType 82), dot-matrix emphasis `Doto` (wordmark and clock only, at most once or twice per screen).

## Screens

PRD §12.0 lists **15 v0.1 screens**; with the variants (offline home, keyboard, the add-folder page and its empty state, content sources with no source, the quick-menu confirm) the v0.1 set is 22 frames. Every frame's bottom strip starts with the version it belongs to (`v0.1`, `v0.2`, `v1.0`).

| File | 12.0 | What to check |
| --- | --- | --- |
| [baseline/01-home.png](baseline/01-home.png) | 1 | Content rows. Focus on one poster. `Settings` sits in the top bar, one D-pad Up away (Menu / Start still opens it too); the default focus path is still the content rows. |
| [baseline/01-home-offline.png](baseline/01-home-offline.png) | 1 (D2) | Same home while the hub is offline: cached snapshot read-only, cards dim, OK does nothing, top bar marks `Offline`. |
| [baseline/02-same-title.png](baseline/02-same-title.png) | 2 | One item listed in two rows. Focus stays on its own card. |
| [baseline/03-no-sources.png](baseline/03-no-sources.png) | 3 | Only “Add content”, with the on-screen OK hint. Empty rows are hidden. OK opens Settings › Content sources. |
| [baseline/04-game-states.png](baseline/04-game-states.png) | 4 | Installed, not installed, downloading. Only the first starts; the others dim, carry a short reason badge and the weaker bracket. |
| [baseline/05-playback.png](baseline/05-playback.png) | 5 | Fullscreen playback, no persistent controls. |
| [baseline/05-return.png](baseline/05-return.png) | 5 | Back returns focus to the card that was playing. |
| [baseline/06-unsupported.png](baseline/06-unsupported.png) | 6 | Item cover stays behind the message, never black. Icon + text, focus on Back. |
| [baseline/07-movie-folders.png](baseline/07-movie-folders.png) | 7 | Content sources list. Rows show folder names only plus a state line from the hub (`42 items`, `Error` — never `On` / `Off`); focus starts on the first row, OK removes it with no second confirm, and removing never deletes files. `Add folder` is a full-strength entry row, last in the list. |
| [baseline/07-movie-folders-empty.png](baseline/07-movie-folders-empty.png) | 7 | No source yet: no rows, focus already on `Add folder`. This is where `Add content` on 12.0·3 lands; the empty-state wording stays there. |
| [baseline/07-add-folder.png](baseline/07-add-folder.png) | 7 | The `Add folder` page: folders the hub can already see, name only (no path, no keyboard), focus on the first candidate. OK adds and returns to 12.0·7; Back returns without adding. |
| [baseline/07-add-folder-empty.png](baseline/07-add-folder-empty.png) | 7 | The same page when the hub offers no folders: one line, `No folders to add yet.`, no box, no button, nothing to focus. |
| [baseline/08-appearance.png](baseline/08-appearance.png) | 8 | Theme, wallpaper, icons, restore defaults. Titles and focus brackets sit above the wallpaper. Four built-in wallpapers now: `Mosaic` is the factory default (v0.2), then `Red`, `Cobalt`, `Pale`, plus your own image. |
| [baseline/09-plugin-on.png](baseline/09-plugin-on.png) | 9 | One plugin tab (D-pad reachable) and one widget shorter than a row, with its own row title. |
| [baseline/10-plugin-off.png](baseline/10-plugin-off.png) | 10 | Tab and widget gone. No tab bar. |
| [baseline/11-search.png](baseline/11-search.png) | 11 | Search entry in the top bar. A movie and a game, focus on one result. |
| [baseline/11-search-keyboard.png](baseline/11-search-keyboard.png) | 11 | The keyboard that belongs to search (Linux has no IME). It types search words only. |
| [baseline/12-settings.png](baseline/12-settings.png) | 12 | Settings home: content sources, appearance, plugins, apps. 12.0·7 and 12.0·8 are its sub-pages. |
| [baseline/12a-settings-lock.png](baseline/12a-settings-lock.png) | 12a (v0.2) | The v0.2 settings home: the accepted 12.0·12 plus `Devices` and, last, `Lock screen` with its state (`Off` by default) — six rows. `70a-settings-devices` is the earlier five-row state. 12.0·12 itself is untouched. |
| [baseline/13-plugins.png](baseline/13-plugins.png) | 13 | One sample plugin with its switch. Off turns 12.0·9 into 12.0·10. |
| [baseline/14-apps.png](baseline/14-apps.png) | 14 | The hidden apps entry (F-09): names only, no icons, no chevron — the rows take focus but the confirm key does nothing in v0.1. Names come from hub config; Browser and Files are examples. |
| [baseline/15-quick-menu.png](baseline/15-quick-menu.png) | 15 | Menu / Start overlay: Settings, Sleep, Restart, Power off. No app list, no lock screen. |
| [baseline/15-quick-menu-confirm.png](baseline/15-quick-menu-confirm.png) | 15 | Restart and Power off ask a second time; Sleep does not. |
| [baseline/20-poster-wall.png](baseline/20-poster-wall.png) | 20 (v0.2) | The immersive view of the All row, not a tab and not v0.1. The badge is the version that will play, and only an item with two or more versions carries one; 6 across × 2 of 7 rows is density, not a product metric. |
| [baseline/21-item-detail.png](baseline/21-item-detail.png) | 21 (v0.2) | One item's detail: the right rail lists `Versions` only — focus a version and OK plays that file, the default is preselected when nothing is playing. **No track list on this page**: tracks belong to a playback session, so the rail just says `Track choice happens in the playback menu.` `Continue S01E03` resumes the last episode; arbitrary episode picking is not offered. No content rating field exists. |
| [baseline/22-videos.png](baseline/22-videos.png) | 22 (v0.2) | Personal videos are a home row, not a tab; this is that row's view. Rows with duration and a progress line where the item was left part-watched, same rule as films. |
| [baseline/22-videos-empty.png](baseline/22-videos-empty.png) | 22 (v0.2) | Folder connected, no videos: `No videos in this folder yet.`, weak focus, no action. A box with no source at all shows 12.0·3 instead. |
| [baseline/30-photos.png](baseline/30-photos.png) | 30 (v0.2) | Album grid; OK opens the photo rather than playing it. Photos only: no film posters or album covers mixed in. |
| [baseline/31-music.png](baseline/31-music.png) | 31 (v0.2) | Two rows: albums, then artists. OK on an album opens 34; OK on a track plays it and lands on 32. |
| [baseline/32-now-playing.png](baseline/32-now-playing.png) | 32 (v0.2) | Music's own page, reached from an album. The queue is the rest of this album. No volume control; starting a film or a game stops the music, so the two never share the screen. |
| [baseline/33-player.png](baseline/33-player.png) | 33 (v0.2) | The video control bar, summoned with Up and hidden again after 5 s idle: OK pauses or resumes, 10 s back, 30 s forward, and the two pills that open 35 and 36. No speed control; 12.0·5 stays without controls. |
| [baseline/34-album-tracks.png](baseline/34-album-tracks.png) | 34 (v0.2) | The album's track list: OK on a track plays it and lands on 32. Track 1 is marked as playing. |
| [baseline/35-player-subtitles.png](baseline/35-player-subtitles.png) | 35 (v0.2) | The Subtitles pill's list; OK picks one and returns to the bar. Focus is in the list, not the bar. |
| [baseline/36-player-audio.png](baseline/36-player-audio.png) | 36 (v0.2) | The Audio pill's list; same shape as 35. |
| [baseline/40-smart-home.png](baseline/40-smart-home.png) | 40 (v1.0) | The smart home row on the home screen — not a page, no entry key: scenes first, devices after, max 8 from the hub. OK runs the default action in place; the status text is the readback. `Offline` / `Unavailable` keep their place. |
| [baseline/42-nas-library.png](baseline/42-nas-library.png) | 42 (v0.2) | A NAS folder is another content source: one row per connected folder, the same cards as the local library — not a file manager. |
| [baseline/50-live-rows.png](baseline/50-live-rows.png) | 50 (v0.2) | `HomeRow.kind = LIVE`, one row per group: Favourites and Recent first, then a playlist group. A card is a channel — no poster art, so the art box carries a stroked TV icon and `live.number`; the second line is the hub's `now`, the bar its `progressMs`. |
| [baseline/51-live-channels.png](baseline/51-live-channels.png) | 51 (v0.2) | One group's channels: number, name, the hub's `now` with its progress, and `next`. Focus inside the list, OK plays. A channel with no EPG says `No programme info` instead of leaving a hole. No all-day grid, no catch-up in v0.2. |
| [baseline/52-live-error.png](baseline/52-live-error.png) | 52 (v0.2) | The live source did not answer: a readable notice over the launcher (the 12.0·6 pattern — red circled `!` plus text), one action `Try again`, and it says the channels from the last scan are still here and still play. |
| [baseline/53-live-playing.png](baseline/53-live-playing.png) | 53 (v0.2) | Fullscreen live: `LIVE` pill (design-system `--accent` / `--accent-ink`) with the channel number and name, then the hub's now / next strip. No seek bar and no pause on live in v0.2. |
| [baseline/60-retro-row.png](baseline/60-retro-row.png) | 60 (v0.2) | `HomeRow.kind = RETRO`: games, not emulators. Games whose core or BIOS is missing dim, carry the hub's short badge (`Missing core` / `Missing BIOS`) and take the smaller half-strength bracket; the focused one shows that weak focus. |
| [baseline/61-retro-blocked.png](baseline/61-retro-blocked.png) | 61 (v0.2) | The blocked game says why (12.0·6 pattern): game cover, red circled `!`, one sentence, focus on `Back`. Nothing starts into a black screen; the hub reported the reason when it catalogued the game. OK sends no action plan — the dialog is local. |
| [baseline/70-android-tv-found.png](baseline/70-android-tv-found.png) | 70 (v0.2) | Android TV from the shell's side: a device row already known to this box with `Connect` at the right, focus on the row. No address to type here and no pairing code in v0.2 (the device is set up in `hub.toml`, mDNS discovery is best-effort). |
| [baseline/70a-settings-devices.png](baseline/70a-settings-devices.png) | 70a (v0.2) | The v0.2 settings home: the accepted 12.0·12 plus a fifth row, `Devices`, last — it is a device entry, not a content source. 12.0·12 itself is unchanged. |
| [baseline/71-android-tv-row.png](baseline/71-android-tv-row.png) | 71 (v0.2) | Connected: the TV adds one content row to Home (`Watch next`, with its own progress) — a row, not an app grid. |
| [baseline/72-android-tv-failed.png](baseline/72-android-tv-failed.png) | 72 (v0.2) | The TV did not answer: same dialog as 12.0·6, one action `Try again`, `Back` closes it. |
| [baseline/80-input-row.png](baseline/80-input-row.png) | 80 (v0.2) | `HomeRow.kind = INPUT` (F-08 moved to v0.2): HDMI devices as cards — device label plus a port icon, never an app icon. `select_input`'s strategy decides what OK does; a source this box cannot switch to stays focusable with a `Can’t switch` badge. |
| [baseline/81-input-failed.png](baseline/81-input-failed.png) | 81 (v0.2) | When the input cannot be switched, one sentence says why (PRD §13.2) — the 12.0·6 dialog again, focus on `Back`. `strategy = none` gets no `Try again`: retrying cannot help. |
| [baseline/82-input-switched.png](baseline/82-input-switched.png) | 82 (v0.2) | After a switch has gone through, the box sits on one static line (`Switched to PlayStation 5`, `Press Back to come home`): no black screen and no readback — `select_input` is not `actuate`, and the TV is showing the real picture. |
| [baseline/90-files-row.png](baseline/90-files-row.png) | 90 (v0.2) | `HomeRow.kind = FILES`: the folders the browser can open, as folder icons with their own names — a folder is an entry, not a poster. |
| [baseline/91-files-browser.png](baseline/91-files-browser.png) | 91 (v0.2) | One folder's `children`: folders first, then files, each with its own name (files keep the extension). `›` means the confirm key opens it; the row marked `Can’t preview` has no chevron, dims and takes the weak bracket. |
| [baseline/92-cannot-preview.png](baseline/92-cannot-preview.png) | 92 (v0.2) | A file this box cannot preview says so plainly (PRD §13.2): the 12.0·6 dialog, one sentence, focus on `Back`, nothing is opened. |
| [baseline/100-lock-empty.png](baseline/100-lock-empty.png) | 100 (v0.2) | Boot lock screen, empty: heavy-veiled wallpaper, `STATION` + clock, four hollow dots, one hint line, 3×4 pad (0–9, delete, `OK`). Shown only when the shell starts with the lock on; no `shell:focus`, no action plan while it is up. |
| [baseline/101-lock-typed.png](baseline/101-lock-typed.png) | 101 (v0.2) | Three digits in: three dots filled, focus on a digit key. OK on the pad submits (the remote's OK does the same). |
| [baseline/102-lock-wrong.png](baseline/102-lock-wrong.png) | 102 (v0.2) | 401: dots clear, one red line `That PIN was not right. Try again.`, pad stays usable. |
| [baseline/103-lock-cooldown.png](baseline/103-lock-cooldown.png) | 103 (v0.2) | 429 with `retryAfterMs`: `Too many tries. Try again in 0:25.` counting down, pad dimmed, weak focus, pressing does nothing. |
| [baseline/110-lock-settings.png](baseline/110-lock-settings.png) | 110 (v0.2) | Lock screen settings: the switch (`Off by default · sleep and wake never ask`) plus `Change PIN`; turning it on with no PIN set goes to 112 first. |
| [baseline/112-pin-set.png](baseline/112-pin-set.png) | 112 (v0.2) | `Set a PIN`: same keypad, four dots, then the same four again on 113. One `PUT /v1/lock/pin` only when both entries match. |
| [baseline/113-pin-confirm.png](baseline/113-pin-confirm.png) | 113 (v0.2) | `Type it again`: a mismatch clears both entries and restarts at 112 (copy in FAILURE-COPY.md). |

Frames 20–22, 30–33, 42, 50–53, 60–61, 70–72, 80–82, 90–92, 100–103, 110, 112–113 and 12a are **v0.2**; 40 is **v1.0**. None of them is v0.1, and every caption says so. There is no device action panel: the confirm key acts in place, so that frame was withdrawn. The assumptions and open questions are in `NOTES-media.md`, `NOTES-photos-music-player.md`, `NOTES-smart-home-nas.md`, `NOTES-live-tv.md`, `NOTES-retro.md`, `NOTES-android-tv.md`, `NOTES-input-sources.md`, `NOTES-files.md` and `NOTES-lock-screen.md`.

No live TV, smart home, or NAS screens in v0.1. Home is not an app grid. Films and games are placeholder library content for the frames.

## Interactive walkthrough

[app/ (keyboard walkthrough pending, #1b)](app/ (keyboard walkthrough pending, #1b)) is the same screens driven by a remote, for reviewing focus and flow instead of reading stills.

- Arrow keys move the focus ring (D-pad geometry, the same brackets and flags the frames draw), **Enter** is OK, **Esc / Backspace** is Back, **m** is Menu, **/** is Search, **L** lists every frame.
- It carries the little state the flow needs: the plugin switch on `13-plugins` toggles between `09-plugin-on` and `10-plugin-off`; the appearance page really swaps the theme (`[data-theme="light"]` from `speed.css`) and the wallpaper; on `07-movie-folders` OK on a source row removes it and the page falls back to `07-movie-folders-empty`.
- Screens are not copied: `` reads every frame's `<body>` into `app/`, and app/ (keyboard walkthrough pending, #1b) parses it at load, strips the stills' review marks and baked focus, then draws its own. **After editing any frame run `node docs/product/mocks/`.**
- Screens with no flow of their own (the reference frames 20–42, 01-home-offline, 04-game-states, 06-unsupported, 11-search, 14-apps, 21/22, 30–36, 40, 42) can still be jumped to from **L** and walked with the arrows; Esc falls back to wherever you jumped from.
- Not interactive on purpose: the caption strip is hidden, and `82-input-switched` / `05-playback` / `53-live-playing` have nothing focusable because the mocks have nothing focusable there either.
- It also plays the five key tones through WebAudio with the same numbers as `design-system/MOTION-SOUND.md` (press `s` to mute), so the sound table can be judged by ear without a build.

## Motion, sound and failure copy (v0.2)

- [design-system/MOTION-SOUND.md](design-system/MOTION-SOUND.md) — the motion tokens (focus bracket pop, row scroll spring, page fade, overlay in/out, D-pad repeat) with the numbers gpui can paste, the five key-tone definitions, the full trigger table (what plays `move` / `edge` / `ok` / `back` / `tab` and what stays silent), the `HES_SOUND=0` rule and the `shell:sound name=<…>` log line QA can check without ears.
- [design-system/FAILURE-COPY.md](design-system/FAILURE-COPY.md) — every failure string the shell shows, pinned to a code, a dialog shape and a frame. That is where the GTV deeplink failure `INTENT_UNRESOLVED` (“the app is not on the TV any more”) is fixed; the shell never writes its own reason.
- [design-system/ROW-TITLES.md](design-system/ROW-TITLES.md) — the home row title table (R4 #9a): every row the hub builds gets a stable area label, `Live TV · <group>` / `Retro games` / `Photo albums` / `Music · Albums`, with the separator, capitalisation and the two rows that keep their old name written down. Strings only — no new rows, no tabs.
- [design-system/VISUAL-REVIEW-RESPONSE-20270101.md](design-system/VISUAL-REVIEW-RESPONSE-20270101.md) - the design line's answer to the external visual design review: item-by-item verdicts, what is design-side vs shell-side, the Doto rule decided on P0-5, and the proposed rework batch.

The top bar's round logo is `apps/web-launcher-mock/design-system/assets/logo_avatar.png` — one copy, shared by the mocks and the shell. The Android TV app keeps its own `res/drawable/logo_avatar.png`.

## Component app (R5 #1, stage 0)

`app/` is the React + Vite app the frames are being ported into: shared components (`TopBar`, `RowHead`, `Card`, `Poster`, `ListItem`, `FocusRing`, `Dialog`, `Keypad`, `ProgressBar`), one data fixture per frame and the scripted Chrome-headless export with its pixel diff (`npm run export`). Slice 0 ported `01-home`; the port is closed at 67 of 67 frames and the hand-written HTML set is retired. Run and contract: `app/README.md`. See also **open for v0.3** above: B progress off the accent colour, C open list rows, D type floors and `.screen.dense`, E the `--ink-3` / `--panel` / `.switch.on` tokens and the missing red `!` on lock `102` - the port keeps those as tokens/props so they stay one-file changes.

## Leftovers from the v0.2 pass (R4 #65)

- **Review-pill tracking - no change.** `.flag`, `.same`, `.inert-tag` and `.spec-tag` carry no `letter-spacing`, and that stays: the design system sets `0` on its own label-scale marks (`speed.css` `.chip`, `.caps`, `.btn-secondary .sub-tag`), and the only `0.04em` in the set is the caption strip's SPEC pill, which is review chrome rather than screen type.
- **`40-smart-home` - the sixth card is an intended peek.** It is cut at the right edge because the row scrolls right; the frame's caption now says `Sixth card peeks on purpose.` and `baseline/40-smart-home.png` was re-exported (the diff is the caption strip only).
- **`21` / `55` chips - no change.** The season and year chips already start on the content column's left edge, like the page title, the `Episodes` heading and the episode plates. `podcast.css .pod-tabs` pulls a tab strip left by 18 px because a tab is bare text; pulling a bordered pill left by its 24 px padding would hang it off the column, so the chips stay where they are.
- **`08-appearance` preview.** The Preview panel now paints the wallpaper the page has selected (Mosaic) instead of the frame's own crop, which read as Red while the accent dot said Mosaic. The image is named in the fixture (`screen.preview.backdrop`, resolved through `assets.js`) and `baseline/08-appearance.png` was re-exported.
- **CSS crops on `20` / `21` / `31` / `32` / `34` - backlog.** Those slots still show a landscape source through a CSS crop (`sheetTile` / `art`), and `assets/crops/` lacks the cuts they need (`2x3` for `dune-part-two`, `the-last-of-us`, `the-batman`, ... and `1x1` for `original-1`, `original-5`, `mixed-2/3/4/6`). Swapping them means extending `assets/crops/make-crops.py` (Pillow), running it and re-exporting those five frames; the crops are made to match the CSS cut, so the look does not change - nothing visual is waiting on it.
