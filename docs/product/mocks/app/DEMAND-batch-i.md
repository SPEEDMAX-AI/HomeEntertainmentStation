# Batch i — demand list against the frozen API

Frames: `20-poster-wall`, `21-item-detail`, `22-videos`, `113-pin-confirm`.
Fixtures: `src/fixtures/<frame>.js` (four files, flat, file name = frame id).
Base: `origin/design/screens-2` @ `eda0614` (= `1e6c146` + the §8 adjudication commit; where §2–§4
disagree with §8, §8 wins — so this list follows A1 focus shape, A3 view names, A4 field names).

Nothing in `app/src/components/**`, `app/src/views/**`, `app/scripts/**` or `mock.css` is edited by this
batch. No colour, font size, radius, spacing or class name appears in a fixture.

## 1. Settled by API.md

| My need | Frozen API | Fixture |
| --- | --- | --- |
| 20's wall | `rows` view, per-row `container: 'wall'` (A3) | `container: 'wall'` |
| 20's tiles | `Poster` — 2:3, `badge` right, `zoom` / `objectPosition` crop (§4) | `posters: [{ src, title, badge?, zoom?, objectPosition?, focus?, flag? }]` |
| row heads | `RowHead` — `title`, `meta`, `specTag` (§4) | 20 `All` 42, 22 `Videos` 12, 21 `Episodes` 9 |
| focus | A1: `focus: true` + sibling `flag` | 20 `Still Water`, 22 row 1, 21 `Continue S01E03`, 113 key `5` |
| flag pill placement | host component (§2, §A1): poster tile 10/10, key above −34, primary button right +22, video row 38/20 | nothing in the fixtures — all four hosts are yours |
| 22's list | `rows` view, `container: 'vlist'` (A3) | `container: 'vlist'` |
| 21's shape | `item-detail` view (A3) | `view: 'item-detail'` |
| 21's backdrop | the view owns the veil; the art is `screen.backdrop` | `backdrop: 'artwork/the-last-of-us.jpg'`, `variant: 'backdrop'` |
| 21's poster | `Poster` `detail` variant | `poster: { src, alt }` |
| 21's seasons | `Chip` (§4) | `seasons: [{ label, active }]` |
| 21's versions rail | `Rail` + `VersionRow` (§4) | `rail: { heading, specTag, blocks }` |
| 113's shape | `pinPage` view = PageHead + `PinDots` + `LockMessage` + `Keypad` (A3) | `view: 'pinPage'` |
| 113's pad | `Keypad` — `keys (id, label, kind)`, `focus`, `weak`, `disabled`, `size`; delete glyph U+232B (§4) | `keypad: { keys, focus: '5', flag: 'Focus' }` |
| deferred defects B–E | tokens in CSS (§5) | no fixture carries one (see §4 below) |

## 2. Re-raises

1. **`wall` row body key — `posters`.** API.md names the `Poster` component and the `wall` container
   but not the row's entry array. I used `posters`, each a Poster prop set (`src`, `title`, `badge`,
   `zoom`, `objectPosition`, `focus`, `flag`), because stage-0 `Poster` is only an `<img>`: the wall
   tile needs the title under the tile and the focus ring on the tile, so 20 makes `title`,
   `focus`/`flag` Poster props (not Card props). If the writer would rather keep the rows view's
   `cards` key and let a `container: 'wall'` row carry Poster-shaped entries, that is a one-word
   change.
2. **`vlist` row body key — `items`, and the two list-row shapes.** §4's `ListItem` union is `SetRow` /
   source-picker row / `FileListRow`; the video rows (`.vrow`: `thumb`, `thumbPosition`, `title`,
   `sub`, `progress`, `duration`, `focus`, `flag`) and the detail's episode rows (`.ep`: `index`,
   `title`, `duration`, `progress`) are not in it. I assume they land as the `videos` / `item-detail`
   view components (pass 3), with the props above. A row without `progress` draws no bar (rows 2 and 4
   of 22 are finished); `progress` is the hub's count, never a percentage string.
3. **`Keypad` focus shape.** §4 gives the pad `focus`; A1 gives `focus: true` + `flag` on the element
   that draws it. I pass `focus: '5'` (a key id) plus a sibling `flag: 'Focus'` on the pad object, and
   `kind: 'confirm'` on the OK key for `.pin-pad .key.confirm`. Confirm the `kind` literal and whether
   the flag text belongs on the pad or the key; either is a one-line change on my side.
4. **`pinPage` field names.** I used the `settings` page vocabulary of batch d (`caps`,
   `pageTitle`) and then flat `dots: { length, filled }`, `message` (plain string; `tone` only matters
   for 102/103), `keypad`, `hint`. Confirm `PinDots` takes `{ length, filled }`, and whether
   `LockMessage` wants a string or `{ text, tone }` — 113 draws no `tone` and no `icon` (!).
5. **`Rail` field shape.** `rail: { heading, specTag, blocks: [{ kind: 'note', text },
   { kind: 'versions', items: [{ label, detail, default }] }] }`. Blocks stay ordered because the notes
   straddle the version list. `default: true` marks the preselected version (`.ver.default`, accent
   dot + accent border); `default` is a reserved word as a key, so rename to `isDefault` if the writer
   prefers. `detail` is the `<small>` text (`HDR · Default`, `SDR`).
6. **21's primary action.** I reuse Dialog's frozen `action { label, flag }` shape plus A1 `focus:
   true` — `media.css` `.actions .hit .flag` puts the pill to the right. Confirm the `item-detail` view
   can draw the same `.btn.btn-primary.hit` markup (shared component or exported action).
7. **`RowHead` prop name.** Fixtures say `specTag` per §4; the stage-0 `RowHead.jsx` on this base still
   names the prop `pill` (writer to rename when landing). 21 reuses `RowHead` inside the detail column
   for `Episodes` — it is a primitive there, not a `rows`-only thing.
8. **`Screen` backdrop.** `21-item-detail.js` passes `variant: 'backdrop'` and `backdrop:
   'artwork/the-last-of-us.jpg'`; the view resolves the asset and sets `--backdrop` (as the HTML frame
   sets it inline), the veil stays `media.css` `.detail-veil`. No colour in the fixture.

## 3. What changed since my pre-freeze fixture version

- `view`: `rows` (20, 22), `item-detail` (21), `pinPage` (113) — was `item-detail` / `pin-page`.
- `pill` → `specTag` on row heads and on the rail heading.
- 20: entries moved from Card props (`artVariant: 'poster'`, `state`/`stateAt: 'right'`,
  `artZoom`/`artPosition`) to Poster props (`src`, `badge`, `zoom`, `objectPosition`) under `posters`.
- 21: the detail data is flat on `screen` (matching 01-home / settings fixtures) instead of nested under
  `detail`; the default version is `default: true`.
- 113: `breadcrumb: [...]` → `caps: 'Menu › Settings › Lock screen'`; the pad's keys gained `id` (and
  `kind: 'confirm'` on OK); the focused key's `focus: true`/`flag` moved to the pad as `focus: '5'` +
  `flag: 'Focus'`; `container: 'pin-pad'` dropped (the `pinPage` view owns it).
- Focus stayed A1 throughout (`focus: true` + `flag`), so no `{ id, flag }` object survived.

## 4. No design literal in a fixture

A scan of all four fixtures finds no colour, `px`/`rem` value, radius, spacing or class string; what
is carried is words (verbatim from the frame HTML), asset tails, artwork crops (`objectPosition`,
`thumbPosition`), the progress numbers (`38`, `62`, `15`), counts, booleans and the pad's key labels.
Every asset tail resolves under `apps/web-launcher-mock/public`.

The deferred v0.3 looks stay one token away because my fixtures never name them: the bars (`.vbar`,
`.ep-bar`) and the framed list rows (`.vrow`, `.ep`) are CSS the views own; `.screen.dense`, the type
floors and the `--ink-3` / `--panel` / `.switch.on` tokens are untouched by my frames. Nothing here
works around or depends on a deferred defect.

## 5. Pass 3 status

Not ported yet — the fixtures are ready for the `wall` / `item-detail` / `videos` / `pinPage` writers
and for the export once pass 3's sha lands. `20-poster-wall` and `22-videos` name views that exist
(gated only on the `wall` / `vlist` row branches); `21-item-detail` and `113-pin-confirm` name views
that pass 3 and pass 2 land respectively.
