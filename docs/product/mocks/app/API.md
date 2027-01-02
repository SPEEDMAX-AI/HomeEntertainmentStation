# Frame app - frozen API (pass 1)

Base: `origin/design/screens-2` @ `40d6fd9`. Owner of every shared file in `app/**` after the freeze: the stage-0 worker (single writer). Everyone else: fixtures only.

The reference is the `c65c88a` PNG set - the row-head fix is Instrument Sans 500, sentence case, 28 px, `.meta` 20 px in `--ink-2`. **An export whose row heads are uppercase Doto is a stale-baseline failure, not a pass.**

This file is the union of the 14 demand lists. Where it is silent, the writer owns the implementation; where it is not, a worker that wants it changed comes back to the design line rather than bending a frame.

## 1. Fixture contract

- one file per frame, flat: `app/src/fixtures/<frame>.js`. File name = frame id = the `?frame=` key. Default export only. No JSX, no class names, no colour, no font size, no radius, no geometry number that CSS already owns.
- fields: `id`, `documentTitle`, `view`, `sheets`, `caption { tag, num, name, note }`, then the view's own data (`screen`, `layers`, `page`, ...). Template: `src/fixtures/01-home.js`.
- `sheets`: the HTML frame's own `<link>` list in its order (`v02`, `live`, `lock`, `media`, `media-playback`, `smart-home`). `mock.css` is always loaded by the bundle. A sheet that redefines a shared class (notably `media-playback.css` `.row-head`) must never be loaded for a frame that does not link it.
- `clock`: a literal `'21:15'` string on every top bar and lock header. `useClock()` stays only as the dev fallback when a fixture omits it.
- assets: path tails under the read-only `apps/web-launcher-mock/public` (`artwork/x.jpg`, `wallpapers/city.jpg`) resolved by `assets.js`; the logo is `design-system/assets/logo_avatar.png`. No fixture carries `../../`.
- a fixture may import a sibling module for shared data (`player-session.js`); a snapshot stays a snapshot - `Continue watching 5` over four cards keeps its 5.

## 2. Focus

- focus is data on the element that draws it: `focus: { id, flag }`, plus `weak: true` where the frame draws the small half-strength ring. `ring` size needs no field: the host component knows it.
- the flag position belongs to the **host component** (prop or variant), never to per-frame CSS: card tile 10/10, key above -34 centred, dialog/button outside right +22, quick-menu row right +18, list row 96 (device row 210), switch left -18 (the switch holds the focus, not the row).
- behind a dialog or a quick menu: no ring, no weak, no flag - the whole launcher layer carries `dimmed: 0.42` (`filter: brightness(.42)`), so a panel's `backdrop-filter` samples dimmed pixels. Never a scrim div, never `opacity`.

## 3. Views (`src/views/index.js`)

| view | frames | shape |
| --- | --- | --- |
| `rows` | 01, 02, 04, 09, 10, 10, 42, 50, 60, 71, 80, 90, 94 ... | existing |
| `underDialog` | 06, 52, 61, 72, 81, 92 | launcher layer dimmed + `Dialog` (cover 172x248 on 06/52/61/72; no cover on 81/92) |
| `quickMenu` | 15 list + confirm | launcher layer dimmed + the 460 px right-rail panel (`kind: 'list' | 'confirm'`) |
| `settings` | 07, 07-add-folder, 12, 12a, 13, 14, 70a, 110, 112, 113 | `bare` screen, `PageHead`, `group`, row list, `Hint` |
| `search` | 11, 11-search-keyboard | top bar, `QueryBox`, results, optional `KeyGrid` |
| `lock` | 100-103 | `LockHeader`, `PinDots`, `LockMessage`, `Keypad` |
| `wall` | 20 | top bar, row head, 6-column `Poster` wall |
| `detail` | 21 | top bar, backdrop veil, 3-column detail, read-only rail |
| `videos` | 22 | top bar, row head, video rows |
| `photos` | 30, 31, 32 | photo grid / album |
| `music` | 31, 34 | album grid / album track list |
| `nowPlaying` | 35, 36 | player + track list |
| `player` | 33 | full-bleed still, player bar, track overlay |
| `livePlaying` | 53 | full-bleed picture + LIVE strip, no chrome, no control bar |
| `files` | 91 | top bar, folder file list |

Grouped by shape. A frame that reads differently from its group comes back to the design line rather than bending a view.

## 4. Components

### The nine - extensions the union needs

- `Screen` - `variant` as today, plus `dim` (`filter: brightness(.42)` on the whole screen subtree).
- `TopBar` - today's props plus `brandDivider` (false when `tabs: []`) and `tabs` with a `specTag`; entries stay `Search` then `Settings`; `net`; `clock`. No new focus stop, no reordering. Glyphs are the frames' own inline SVG paths (search, gear), not lucide.
- `RowHead` - `title`, `meta`, plus `specTag` rendered in the heading flow (positioned by CSS, not by the frame).
- `Card` - today's props plus an icon-art variant (live TV, smart home, retro, input, folder), `number` in the art box top-left (live channels), `sub` (second line), and the `viewAll` variant (dashed outline, no art, big chevron). The focus ring keeps wrapping the art tile only.
- `Poster` - 2:3, `badge` right, `zoom` / `objectPosition` crop.
- `ListItem` - the union has three list-row shapes, not one: `SetRow` (settings: icon, label, `sub` nested **inside** the label div, chevron, `tag`, `standalone`), source/picker row (07), `FileListRow` (91). All read their framing from tokens so C stays a one-file edit.
- `Dialog` - `title`, `body`, `cover`, `action { label, flag }`, `icon: 'error'` (red circled `!` 46x46), `variant: 'cover' | 'plain'`.
- `Keypad` - numeric 3x4: `keys` (id, label, kind), `focus`, `weak`, `disabled`, `size`. The delete glyph is the character U+232B, never an icon.
- `ProgressBar` - `value`, `kind: 'card' | 'download' | 'live' | 'player'`, `maxWidth`.

### New (union)

`PageHead` (caps + page title), `Hint`, `SpecTag` (one pill primitive, placement by the host), `WidgetStrip` (its own row head + `.widget-body`, not focusable), `Switch` (66x36, `on`, holds its own focus), `ChoiceGroup` / `ChoiceTile` (08 swatches, `preview` discriminant), `EntryCard` (03 empty-home entry), `IconCard` (input / folder rows), `QuickMenu` (460 px rail, list + confirm), `PinDots`, `LockMessage` (`tone` prop), `LockHeader` + `DotClock` (one `.dcolon` markup shared with `TopBar`), `KeyGrid` (QWERTY, `11-search-keyboard`), `QueryBox`, `LivePlayer` (53), `LiveChannelCard` (50), `ChannelRow` (51), `viewAllCard`, `PlayerBar` / `ControlButton` / `TrackPill` / `TrackListOverlay` (33/35/36), `AlbumTracks` (34), `Chip` / `VersionRow` / `Rail` (21), `ThumbTile` (tile crop, 30/31/32/34), `EmptyLine`.

`icons.jsx` is the one additive shared file: exact SVG paths from the frames (with their per-glyph `stroke-linecap` / `stroke-linejoin`), never lucide. A worker needing a glyph asks; they do not add it.

## 5. Deferred defects B-E - tokenised, never baked

The current PNGs are the fidelity reference **and** the source of four known-wrong looks deferred to v0.3. Each must be one token or one component default away:

- **B** progress bars: fill lives in a token that is `var(--accent)` today and `var(--ink)` later.
- **C** list rows: framing lives in `--row-surface` / `--row-border` / `--row-radius`, `var(--surface)` / `var(--border)` / `14px` today, open later.
- **D** type floors and `.screen.dense` (23 px): sizes stay in CSS only; no component computes one and no fixture carries one.
- **E** `--ink-3`, `--panel`, `.switch.on` and the lock-102 `!`: tokens today; the `!` is `LockMessage`'s `icon` prop, absent now.

A fixture that hard-codes a colour, font size or radius is bounced back.

## 6. Export

`node scripts/export.mjs [frame ...]` - every fixture when no id is given; one line per frame (`differing pixels <n> of 2073600, max channel delta <d>`); exit 1 if any frame differs. The reference stays `docs/product/mocks/<frame>.png` (read-only), output goes to `app/out/`. Fonts are awaited before the shot.

## 7. Order of work - one writer, three passes

1. **Pass 1 - what batch a needs**: `EntryCard`, `Card` states/weak/brackets, `TopBar.brandDivider`, `Screen.dim`, the `rows` view for offline / empty rows, the annotation slots. Small; then batch a ports.
2. **Pass 2 - overlays + pages**: `underDialog`, `quickMenu`, `settings`, `search`, `lock` views with their components (covers batches b, c, d, e, f, g, h, n).
3. **Pass 3 - media**: `wall`, `detail`, `videos`, `photos`, `music`, `nowPlaying`, `player`, `livePlaying`, `files` with their components (batches i, j, k, l, m).

Each pass: the single writer commits on `design/mocks-react`; the design line reviews (fixtures against frames, path scope, pixel diff re-run) and hands one sha to the manager and the architect.