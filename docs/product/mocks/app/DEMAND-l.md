# Component demand list — batch `l` (frames 40, 42, 50, 51)

Phase A report to the design line, rebased onto `origin/design/screens-2` @ `40d6fd9`
(stage-0 app). Fixtures now sit at the published path and copy
`src/fixtures/01-home.js`'s shape:

| Frame | Fixture |
| --- | --- |
| 40 smart home row | `app/src/fixtures/40-smart-home.js` |
| 42 NAS library | `app/src/fixtures/42-nas-library.js` |
| 50 live rows | `app/src/fixtures/50-live-rows.js` |
| 51 live group channels | `app/src/fixtures/51-live-channels.js` |

Each is `{ id, documentTitle, view, sheets, caption, screen }`, caption verbatim, cards data
only. **No colour, font size, radius or class name appears in any of the four fixtures** —
the only class-ish tokens are the card/row family names the app's own `Card` / `Screen`
props already document (`'lv'`, `'live-home'`). Everything a known-wrong-but-accepted
defect needs (accent bar, framed rows, type floors) stays in the CSS the component emits;
the fixtures never carry the value.

**Not needed by this batch:** `Dialog`, `Keypad`. No frame of mine opens a dialog, draws a
keypad, or takes the weak half-strength bracket.

---

## 1. Views asked for

`src/views/index.js` has `rows` today. My four frames need:

| Frame | `view` | Why |
| --- | --- | --- |
| 40 | `rows` | Fits as it is: `screen.rows`, card `progress`, `pill` on the smart-home row. One focus on the first smart-home card (`focus: true` + `flag: 'Focus'`). |
| 50 | `rows` | Fits as it is, with `screen.variant: 'live-home'`. Three live rows at the default scroller padding push the third row's second line under the caption strip; `live.css` already has the tighter `.screen.live-home .scroller`, so `Screen`'s existing `variant` prop is all this needs. |
| 42 | **`page`** | The rows shape **plus** a page head (`h1.page-title` with a spec-tag beside it and one summary line under it) and a footer `p.hint`. Either a `page` view, or `RowsView` renders `screen.page` / `screen.hint` when present — your call; the fixture names `page` so nothing is silently dropped. |
| 51 | **`live-group`** | Not the rows shape at all: no top bar, a `caps` line and a page title, then a list of channel rows, then a hint. Needs a view plus the `ChannelRow` component (§4). |

## 2. `Card` — what the four frames need that the template does not have

`01-home`'s card is poster art + title + optional progress. My frames add four things:

### 2a. `icon` — an art box that holds a stroked glyph, not a still

40's smart-home row and all of 50's channel cards. The art box keeps its 156 px box and 12 px
radius but draws a centred 62 px glyph in `--ink` over `--surface`, outlined 1 px `--border`,
with **no `<img>`** (`asset(art)` would throw: these cards have no artwork). `Card` currently
requires `art` and always renders the `<img>`.

- 40: `icon: 'scene' | 'home' | 'light' | 'thermostat' | 'fan' | 'cover' | 'switch'`.
- 50: `icon: 'tv'`.
- 40 devices also pass `variant: 'sh-dev'` — the frames' `.card.sh-dev .sub` rule is what makes a
  device's status line one step larger than a content card's. If you prefer a semantic token over the
  sheet's class name, name it and I rewrite the fixture; the CSS value stays in `smart-home.css`.

### 2b. `number` — the channel number inside the art box (50)

`live.number` from the hub, drawn top-left **inside** the art box (not the pill corner), in the
label face and `--ink-2`, 22 px, 16/12. Optional: without it the number is simply not drawn.
`live.css` already owns `.lv-num`.

### 2c. `noEpg` — a channel the hub has no programme for (50, 51)

On 50 (`Weather Now`): the card keeps its place and its title, **loses the progress bar**, and
its second line says `No programme info` in `--ink-3` (`.card.lv.no-epg .sub`). The fixture passes
`noEpg: true` with `sub: 'No programme info'` and no `progress`.

### 2d. `dim` — the two smart-home readback states (40)

`dim: 'offline'` / `dim: 'unavailable'` dims the glyph and the status line to `--ink-3`; the card
keeps its place and its name. NB the frames' class for the second is `.card.unavail`, not
`.unavailable` — if the frozen prop is `state` or `dim`, map it inside `Card`; the fixture keeps
the word the hub sent as `sub` (`Offline` / `Unavailable`).

### 2e. The viewAll tile (50, last card of every row)

A card-shaped tile with **no poster art**: transparent art box with a dashed `--border-strong`
outline, a centred 54 px chevron in `--ink-2`, and the title in `--ink-2` (`All 5` / `All 4` /
`All 42`). The fixture passes `variant: 'va', icon: 'chevron-right', title: 'All 5'`. Routing is
behaviour, not pixels, but this is the entry to 51 (`V0.2-WIRE §7`: LIVE → that group's channels).

### 2f. Channel-card focus pill

On a channel card the focus pill sits **top-right** (`live.css .card.lv .flag { left: auto; right:
10px }`), because the channel number owns the top-left. `Card` already renders `flag` inside the
tile; nothing new is needed as long as `variant: 'lv'` reaches the card's class list.

## 3. `ProgressBar` — two placements, one look

Same treatment (6 px, 99 px radius, track `--track-bg`, fill `--accent`), two geometries:

- **over the art**, inset 14 px: 40 `Continue watching` (32/68/61/74) and all of 50 (55/30/8/72,
  45/63/20). `ProgressBar value` already does this.
- **in the now column on 51**: block-level, full column width, `margin-top: 12px` (`.lv-bar`). Asks
  for a `kind` on `ProgressBar` beside today's `'prog'` / `'dl'` — the value is still just 0–100.

Values are the percentages the frames draw, as in `01-home`; no fixture converts `progressMs`.

## 4. `ChannelRow` — the one genuinely new component (51)

Not `ListItem` (that is label + sub + icon + chevron) and not `Card`. The live group page is a
list of four-column rows (`.lv-ch` in `live.css`): number / name / now / next. Per row:

| Prop | Detail |
| --- | --- |
| `number` | the channel number, label face, `--ink-3`; absent means the column is simply empty (the frames note the number is optional on the wire). |
| `name` | channel name, 32 px title face, single line with ellipsis. |
| `now` | two-case, same value as §2c: programme → title + time range (`22:00–22:30`) + `ProgressBar`; missing → `No programme info`, no bar (`.lv-none`). |
| `next` | `{ label: 'Next', title, at }` or null. `label` is the frame's own copy (uppercase label face, `--ink-3`), `at` the start time. Right-aligned column; **no EPG leaves the column empty, not absent** — the row keeps its four columns. |
| `focus` + `flag` | first row: `bk bk-lg` around the **whole row**, pill `Focus · OK plays`. `live.css .lv-ch .flag` puts the pill above the row (`left: 0; top: -36px`) — the list's 44 px top margin is what keeps it clear of the page title. |

The row's box (`--surface`, 1 px `--border`, 14 px radius, `min-height: 118`, `margin-top: 20`,
grid `84px 430px 1fr 330px`, gap 32, padding `0 28px`) is `live.css`, not props. That framed row
is one of the deferred v0.3 items (target: open rows) — the component should own the frame, so
opening the rows later is one CSS/component edit and not four fixture edits. My fixture only
carries `number`, `name`, `now`, `next`, `focus`, `flag`.

## 5. `icons.jsx` — glyphs to add

`icons.jsx` says a new glyph is copied from its frame file once and reused, so this is a list,
not a request to change its shape: `scene`, `home`, `light`, `thermostat`, `fan`, `cover`,
`switch` (40), `tv` (50/51), `chevron-right` (50 viewAll). Two smart-home glyphs (`thermostat`,
`switch`) have a **filled dot inside an otherwise stroked path** (`fill: currentColor; stroke:
none`, `.ico .knob`) — the glyph must let that knob follow `currentColor` so it dims with the rest
on an offline / unavailable card.

## 6. `PageHead` and `Hint`

- 42: `h1.page-title` (`nas-01`, 52 px title face) with a spec-tag **absolutely** placed to its
  right (`.page-title .spec-tag`, `left: 100%`, centred), then the summary line under it
  (`SMB share · 2 folders connected · the files stay on the share`, label face, `--ink-2`).
- 51: a `caps` line (`Live`) then the page title (`News`), no tag.
- `p.hint`: 22 px `--ink-2`, `max-width: 1080px`, `--ink-2`; its top margin differs (30 on 42, 26 on
  51) — worth a margin prop or a per-view value, not a literal in the fixture.

## 7. Shared CSS

- No change requested to `mock.css`, `live.css` or `smart-home.css`: the four frames link their own
  sheet from `sheets` (`smart-home` on 40/42, `live` on 50/51), and the class names the components
  already emit are the ones those sheets key on.
- My earlier fold request stands as accepted: `.row-head .spec-tag { position: static }` is declared
  identically in `smart-home.css`, `live.css` and `v02.css`; it belongs in one place once `RowHead`
  owns the tag (it already renders `pill`).
- `.sh-art` / `.lv-art` are the same box (`flex`, centred, 1 px `--border`) and `.va-art` differs
  only by the dashed outline and transparent background — one icon-art box with a border switch
  reproduces all three, if you want fewer rules.

## 8. Accepted defects — how the fixtures keep out of them

None of the deferred v0.3 items is written into my fixtures:

- **Progress in the accent colour** (target `--ink`, item B): fixtures pass `progress` as a number
  only; `.prog` / `.lv-bar` keep the colour, so the v0.3 fix is one CSS edit.
- **Framed list rows** (target open rows): 51's channel rows are `lv-ch` boxes in `live.css`; the
  fixture carries no box, no border, no radius.
- **Type floors / `.screen.dense`**: no font size in any fixture; the `sh-dev` and `lv` tokens
  select a family whose sizes already live in the sheets.
- **`--ink-3` / `--panel` / `.switch.on` tokens**: untouched — my frames only use the readback
  dim through `dim`, which the component maps to the existing rules.

## 9. Per-frame component matrix

| | 40 smart home | 42 NAS library | 50 live rows | 51 live group |
| --- | --- | --- | --- | --- |
| `Caption` | ✓ | ✓ | ✓ | ✓ |
| `TopBar` | ✓ | ✓ | ✓ | — (`bare`, no bar) |
| page head | — | ✓ (tag beside title + sub line) | — | ✓ (caps + title) |
| `Row` / `RowHead` | ✓ ×3 (+pill on the smart-home row) | ✓ ×2 (+path pill on both) | ✓ ×3 (+pill on Favourites) | — |
| `Card` poster | ✓ ×4, ✓ ×4 (bars on the first row) | ✓ ×5, ✓ ×3 | — | — |
| `Card` icon art | ✓ ×8 (2 dimmed, 5 with a status line) | — | — | — |
| `Card` channel | — | — | ✓ ×4, ✓ ×3, ✓ ×4 (1 `noEpg`) | — |
| `Card` viewAll | — | — | ✓ ×3 | — |
| `ChannelRow` | — | — | — | ✓ ×5 (1 with no EPG) |
| `FocusRing` + `flag` | ✓ tile | ✓ tile | ✓ tile (pill top-right) | ✓ whole row (pill above) |
| `ProgressBar` | ✓ ×4 (over art) | — | ✓ ×10 (over art) | ✓ ×4 (in the now column) |
| `Hint` | — | ✓ | — | ✓ |
| `Dialog` / `Keypad` | — | — | — | — |

## 10. Open points for the freeze

1. `view: 'page'` for 42 — a new view, or `RowsView` growing optional `screen.page` /
   `screen.hint`? One line in my fixture either way.
2. `view: 'live-group'` for 51 — new view, agreed.
3. `Card`'s prop names for §2: `icon`, `number`, `noEpg`, `dim`, and whether the family tokens stay
   `variant: 'lv'` / `'sh-dev'` / `'va'` (the sheets' own words) or become semantic.
4. Whether `ChannelRow`'s `now` should be flattened to match `Card`'s `sub` + `progress` + `noEpg`.
   I kept the pair because 51 shows a time range and a `next` column that 50's card has no room for.

