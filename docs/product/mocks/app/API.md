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

## 8. Adjudications (frozen - supersedes sections 2-4 where they disagree)

**A1. Focus shape (final, pass 1 implements it).** A focused element carries `focus: { id, flag }` - the id is row-scoped for content (`continue-watching/dune-part-two`) or element-scoped for a control (`switch:plugin-reminders`, `key:5`); the pill text lives in `flag` and there is **no standalone `flag` prop**. An unfocused element that draws the half-strength mark uses `brackets: true` + `weak: true` and no flag. This is what pass 1 put on `Card` and `01-home.js`, and all five batch-a frames export at 0 diff with it.

**A2. Dim.** a boolean `dimmed: true` on the layer behind an overlay - never a number (section 1). The 0.42 lives in mock.css (`.behind`); pass 2 switches `Screen`'s `dim` prop to read it from CSS rather than from the fixture.

**A3. View names (final).**
- `rows` - home and row frames; optional `screen.page` (h1 + tag + summary) and `screen.hint` (42); `rows: []` + `screen.empty` (03); per-row `container` `'scroller' | 'wall' | 'vlist'` (20, 22); `screen.widgets` (09, an array - WIRE section 8 allows one per row).
- `underDialog` - `screen.behind` (any launcher layer; when it is not rows it names its own `view`: `settings` for 72, `files` for 92) + `screen.dialog`; `dialog.variant: 'cover' | 'plain'`. **72 is `plain`** (no cover - correcting section 3).
- `quickMenu` - `screen.behind` + `screen.quickMenu { kind: 'list' | 'confirm', heading, rows }`. The field is `behind`, not `launcher`.
- `settings` - bare screen, `PageHead`, `items` (a group is `{ kind: 'group', title, items, hint }` inside `items`), `hint`: 07, 07-empty, 07-add-folder, 12, 12a, 13, 14, 70, 70a, 110.
- `appearance` - 08 (two-column: `ChoiceGroup`s + preview panel + `Restore defaults`).
- `search` - 11, 11-search-keyboard.
- `pinPage` - 112, 113 (PageHead + PinDots + LockMessage + Keypad).
- `lock` - 100-103 (LockHeader + PinDots + LockMessage + Keypad).
- `stage` - 05-playback (one full-bleed image, no chrome) - **pass 2**.
- `player` 33/35/36, `album` 34, `photos` 30, `music` 31, `nowPlaying` 32, `livePlaying` 53, `item-detail` 21, `files` 91, `liveGroup` 51.

**A4. Field names.** `screen.behind`, `screen.quickMenu`, `screen.dialog`, `screen.widgets` (array), `meta` for the hub count, `hint: { text, variant: 'dev-hint' }`, `action: { label: 'Remove' }` on a source row, `icon: '<name>'` resolved by the view through `icons.jsx` (never an element in a fixture), `fixtures/shared/` is sanctioned for shared data modules (the registry glob does not cross a `/`), and `registry.js` gets `module.default?.id` so a bad fixture cannot break the index.

**A5. Glyphs** stay centralised through the single writer: each demand doc lists its glyph ids with exact path data and per-glyph caps/joins; the writer lands them per pass in `icons.jsx` and exports the name -> element map.

**A6. Export CLI** is `node scripts/export.mjs --frame <id> [...]` (all fixtures when no id is given).

**A7. Pass map.** Pass 2 = `underDialog`, `quickMenu`, `settings`, `appearance`, `search`, `pinPage`, `lock`, `stage` and their components (`PageHead`, `Hint`, `Switch`, `WidgetStrip`, `ChoiceGroup`/`ChoiceTile`, `QuickMenu`, `PinDots`, `LockMessage`, `LockHeader`/`DotClock`, `QueryBox`, the `Keypad` additions, `Dialog` variants, `IconCard`, `EntryCard` if not in pass 1). Pass 3 = `item-detail`, `videos` (`rows` `vlist`), `photos`, `music`, `nowPlaying`, `player`, `album`, `livePlaying`, `liveGroup`, `files` and their components.

## 9. Parallel build (manager ruling - supersedes "one writer for everything")

- **Step 1 (stage-0 writer, first): make adding a view or a component a file drop.** `views/index.js` globs `./*.jsx` (the view registers by file name); `main.jsx` globs `src/css/*.css` (eager) so a family ships its own stylesheet; icons live per family in `components/<family>/icons.jsx`. After that the only shared files are `registry.js`, `assets.js`, `main.jsx`. Tokens stay in the design system; B-E stay one-token switches.
- **One owner per family**: a view file `src/views/<Name>.jsx` plus its own `components/<family>/` (view, components, icons, css). New files only.
- **Never edit an existing shared file**: `Card`, `RowHead`, `TopBar`, `Frame`, `Screen`, `Row`, `Dialog`, `Keypad`, `Poster`, `ProgressBar`, `FocusRing`, `Caption`, `ListItem`, `EntryCard`, `icons`, `views/index.js`, `registry.js`, `sheets.js`, `assets.js`, `mock.css`, `speed.css`. Ask the stage-0 writer for those. New files are always fair game.
- **Registration**: the view owner sends the writer the view name for `views/index.js` and any glyph ids for `icons.jsx`; the writer lands them in his own commit.
- **Acceptance**: `node scripts/export.mjs <frames>` prints 0 differing pixels for the owner's frames, or the owner reports the diff box when a shared-file change is still pending. No colour, font size or radius literal in a view or fixture - B/C/D/E stay tokens.

Owners (dispatched 2027): `settings` -> batch c (07, 07-empty, 07-add-folder, 12, 12a, 13, 14, 70, 70a, 110) | `pinPage` -> batch h (112, 113) | `search` -> batch m (11, 11-keyboard) | `appearance` -> batch e (08) | `underDialog` -> batch b (06, 52, 61, 72, 81, 92) | `quickMenu` + `stage` -> batch d (15, 15-confirm, 05-playback) | `lock` -> batch g (100-103) | `wall` + `videos` + `item-detail` -> batch i (20, 22, 21) | `photos` + `music` + `nowPlaying` -> batch j (30, 31, 32) | `player` + `album` -> batch k (33, 35, 36, 34) | `liveGroup` + `livePlaying` -> batch l (51, 53) | `files` -> batch n (91).

**Shared-file work stays with the stage-0 writer** (existing files only; anything new belongs to its family): `Card` icon-art (`icon`, `number`, `sub`, no `art`), `Dialog` `variant: 'plain' | 'cover'` + `body`/`icon`, `Keypad` `confirm`/`weak`/`disabled`/`size`, `TopBar` exporting `DotClock`, the extra list-row shapes, `Poster` `zoom`/`badge`, `ProgressBar` `kind` variants, `RowsView` (`screen.widgets`, `vlist`, `page`, `hint`), `icons.jsx` glyphs, `views/index.js` registration.

Batch a keeps porting on pass 1 (`a606ea5`) - it needs no shared change.