# Batch a — component demand list (Phase A)

Frames: **01-home-offline**, **02-same-title**, **03-no-sources**, **04-game-states**.
Fixtures: `docs/product/mocks/fixtures/batch-a/*.js`.
Written before the API freeze; no component code, no shared-file edits. Everything
below is derived from those four frames' markup and `mock.css` / `speed.css`.

## What the four frames actually draw

| frame | screen | rows / cards | focus | extra marks |
| --- | --- | --- | --- | --- |
| 01-home-offline | default | 3 rows / 12 cards, all `inert` | row 1 card 1, **weak** | `Focus · OK does nothing` pill; top bar `Offline` |
| 02-same-title | default | 3 rows / 11 cards, all `ready` | row 1 card 1, strong | `Focus` pill + `Also in All` / `Also in Continue watching` pills |
| 03-no-sources | default | 0 rows, one empty-state entry | the entry, strong | `Focus` pill; on-screen OK hint |
| 04-game-states | **`games`** | 1 row / 3 cards: `ready`+play, `inert`, `loading` | row 1 card 1, strong | `Focus` pill, `Reachable · OK does nothing` pill, `Not installed` / `Downloading 42%` badges, small brackets on the two unfocused non-runnable cards |

Element inventory (all four frames, together): `.frame` `.caption` `b`/`.num`/
`.screen-name`/`em`, `.screen` (+ `.games`), `header.tv-top` `.tv-brand.plain`
(img + `.wm.dot-txt`), `.tv-right` `.tv-search` `.tv-settings` (`.tv-ic` + `.label`),
`.tv-net` (`.ok-dot`/`.off-dot` + `.label`), `.tv-clock.dot-txt` + `.dcolon`,
`section.row` `.row-head` `h2`/`.meta`, `.scroller`, `article.card` > `.tile`
(`.bk` x4, `.flag`, `.same`/`.inert-tag`) > `.art` (`img`, `.prog`, `.dl`,
`.play`, `.state`), `.title`, and `.empty` > `.entry.t-panel` (`h1`, `p`, `p.hint`).

## Component by component

### TopBar — all four

| prop | values in my frames |
| --- | --- |
| `wordmark` | `'Station'` (dot-matrix, uppercase — typography, not data) |
| `wordmarkDivider` / no tabs | `false` / `tabs: []` — `.tv-brand.plain`: no right border, no margin, no plugin tab |
| `entries` | `[Search, Settings]`, icon + label, both **inactive** (no accent dot, no `.on`) |
| `network` | `{ state: 'online' \| 'offline', label: 'Online' \| 'Offline' }` — non-focusable; green `ok-dot` vs `--status-err-ink` `off-dot` |
| `clock` | `'21:15'`, rendered with the two-dot `.dcolon`, tabular figures |

Needs: the tabs array may be empty; the two bookend entries sit before the network
status; both entries keep the boxed 40 px `.tv-ic` with the **mock's own 18×18
stroke-1.8 SVG paths** (the search circle+arm and the gear). If the port swaps in
lucide's `Search` / `Settings`, the icon geometry changes and the PNG diff is
non-zero — please keep the mock's paths.

### Row container / Scroller — 01, 02, 04 (not one of the nine)

`section.row` = `RowHead` + `.scroller` (flex, gap 40, padding 22/10/28). The nine
named components do not include a row/scroller; it is the frame's layout. Cards
inside inherit the `.screen.games` sizes in 04. When `rows` is empty (03) **no
scroller is drawn at all**.

### RowHead — 01, 02, 04

`title` (sentence case in data: `Continue watching`, `Recently played`, `All`),
`metaCount` (number only: `5`/`4`/`42`, `4`/`3`/`12`, `3` — the hub's total, not the
number of cards drawn). Note `mock.css`'s `.row h2` rule currently wins over
`.dot-txt`, so these render Instrument Sans 500 28 px, natural case — the fixture
stores sentence case and the CSS decides.

### Card — 01, 02, 04

| prop | values |
| --- | --- |
| `art` | artwork path (`/artwork/…`, `/wallpapers/…`) |
| `title` | card title, ellipsised |
| `state` | `'ready'` \| `'inert'` (art `grayscale(1) brightness(0.45)`, title `--ink-2`) \| `'loading'` (art `saturate(.3) brightness(.55)`, title `--ink-2`) |
| `progress` | `0.32` / `0.68` / `0.61` / `0.74` — thin **accent** bar inside the art |
| `download` | `0.42` — thicker **ink** bar inside the art; the badge and the bar must agree |
| `play` | `true` on the installed game only — the triangle overlay at the art's bottom-left |
| `badge` | `'Not installed'` / `'Downloading 42%'` — the `.state` short reason badge, panel bg + blur, top-left of the art |
| `focus` | `'strong'` \| `'weak'` \| `null` (at most one strong per screen) |
| `annotations` | the `flag` / `pill` / extra `bracket` review marks (see Gaps) |

Sizes come from the frame variant (`.screen.games`: 420 wide, art 236, title 30),
not from props — unless the frozen API prefers an explicit `size`; either way the
values must be the CSS ones.

Inert/loading cards keep their `progress`/`download` bar and their badge; a
non-runnable card never loses its artwork.

### FocusRing — all four

| prop | values |
| --- | --- |
| arm size | `'lg'` (32 px arms, inset −12) for strong focus; `'sm'` (15 px arms, inset −8) for weak focus **and** for 04's two annotation brackets |
| strength | `'full'` (opacity 1) \| `'weak'` (`opacity: 0.45` on the brackets) |

Two wrapper usages both appear here:

- on a **card** the ring wraps `.tile` only, so the title stays outside the brackets (01, 02, 04);
- on the **empty-state entry** it wraps the panel (03).

Weak focus is **smaller and at 45 %**, i.e. the small bracket with reduced alpha —
not the large bracket dimmed. `mock.css` has `.weak .bk { opacity: 0.45 }`, and 01's
focused card carries `bk` (small), not `bk-lg`.

### ProgressBar — 01, 02, 04

Two variants, both inset 14 px from the art's edges and both bottom 14:

| variant | height | track | fill | value |
| --- | --- | --- | --- | --- |
| `progress` (resume) | 6 px | `--track-bg` | `--accent` | 0.32 / 0.68 / 0.61 / 0.74 |
| `download` | 8 px | `--track-bg` | `--ink` | 0.42 |

`mock.css` currently hardcodes `.dl i { width: 42% }`; the fixture carries `0.42`
so the bar and its `Downloading 42%` badge read from one value. Same geometry is
reused by the row cards in other batches (50-live etc.), so please make the fill
width a prop rather than a CSS constant.

### Poster, ListItem, Dialog, Keypad — **not needed by these four frames**

No poster wall, no list rows, no dialog, no keypad in batch a. Keep them out of my
fixtures; I will not touch them in Phase B.

## Gaps — what the nine named components do not cover

1. **Frame wrapper** (stage 0): `.frame` + the caption strip + `.screen` (wallpaper +
   veil, 148/88/60 padding, the `.games` variant class from `screen.variants`).
   Must render the caption (`SPEC` pill, `num`, `screen-name`, `<em>`) verbatim —
   including the em dash in `Home — offline`.
2. **Row / Scroller**: no component in the nine owns row layout, the row gap or the
   games sizing.
3. **Empty-state entry card** (03): `.empty` (800 px, centred) > `.entry.t-panel`
   (900 px, padding 52/60) with h1 64 px, body 32 px, `.hint` 22 px, large bracket,
   `Focus` pill. `Dialog` is a different shape (1040 px, centred at 46 %, over a
   dimmed launcher) — please add an `EntryCard` rather than overloading `Dialog`.
4. **Review annotation pills** — `flag` (top-left of the tile), the two top-right
   pills `same` ("Also in All") and `inert-tag` ("Reachable · OK does nothing"),
   and the annotation bracket on unfocused cards. They are in the PNGs, so they
   must be rendered, but they are spec marks, not product UI. They all sit **inside
   `.tile`**, positioned against the art — so the Card needs an annotation slot
   (or the frame needs to wrap the card), not a post-hoc overlay.
5. **Card short reason badge** (`.state`, `Not installed` / `Downloading 42%`):
   panel background + 20 px blur, top-left over the art. Not in the nine.
6. **Play triangle overlay** (`.play`): ink triangle with a drop shadow at the
   art's bottom-left — needed by 04's installed card.
7. **Weak focus** (`strength: 'weak'`, small bracket + 45 % alpha): `speed.css`,
   the design system, has no weak focus; the frames' rule (README, "Focus") must
   live in the shared layer or 01 and 04 cannot be reproduced.
8. **Annotation bracket on a non-focused card**: 04 draws the small bracket on
   both non-runnable cards while they are unfocused (60-retro-row, by contrast,
   does not). Please keep a prop for it; otherwise that frame is a guaranteed
   pixel diff.

## Requests for the API freeze

- **Focus key is row-scoped.** `focus.target = { rowId, cardId }` (12.0·3 uses
  `{ entry }`). A bare item id cannot express 12.0·2.
- **Per-card state**, not just a screen-level flag: 04 mixes the three states in one
  row. (01's offline snapshot happens to set them all to `inert`; if the shared
  layer would rather derive that from `topBar.network.state === 'offline'`, say so
  and I will drop the per-card repetition in Phase B — one source of truth, please
  not both.)
- **Sentence case in data**, uppercase/type styling in CSS (as `ROW-TITLES.md`
  already rules).
- **Asset roots**: my fixtures use public-relative `/artwork/…` and `/wallpapers/…`
  (the `launcher.js` idiom); state in the freeze how a fixture path resolves, and
  where the shared fixture set lives (`docs/product/mocks/fixtures/batch-a/` is a
  proposal — move/rename me at the freeze and I will follow).
- **Card `badge`/`download`/`play`/`progress` are data**, and `download` drives the
  bar width (see above).
- **`annotations` (flag / pill / bracket) are separate from product state** so the
  port can drop them for a real app and keep the frames reproducible.

## Pixel-parity traps in these four frames

- 01: every art dimmed `grayscale(1) brightness(0.45)`, every title `--ink-2`, and
  the focused card takes the **small** bracket at 45 %.
- 01: the caption sentence's apostrophe in `top bar's` is ASCII, and the screen
  name uses an em dash — both already verbatim in the fixture.
- 02: `Dune: Part Two` appears twice with different pills (`Also in All` on the
  continue copy, `Also in Continue watching` on the All copy); the second copy has
  **no** progress bar and no brackets.
- 03: no scroller, no rows; `.entry` is `t-panel` + large bracket; the `›` in
  `Press OK to open Settings › Content sources.` is U+203A.
- 04: `games` sizing; `Downloading 42%` badge **and** the bar; the inert card keeps
  its badge while its title dims; focus brackets on three cards at once (one lg,
  two sm at 45 %).
