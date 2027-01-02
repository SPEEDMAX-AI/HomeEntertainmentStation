# Batch m — frames 52, 53, 60, 61

Base: `origin/design/screens-2` @ `eda0614` (API.md §1-§8, the §8 adjudications included).
Fixtures: `app/src/fixtures/{52-live-error,53-live-playing,60-retro-row,61-retro-blocked}.js`,
shape from `src/fixtures/01-home.js`. Data only: no markup, no class names, no colour,
no size, no geometry CSS already owns.

The API settled everything this batch asked for. What is left in this doc is the one
thing §8 A5 asks of a worker's demand doc — the glyph this batch needs, with its exact
path data — plus the live-chrome numbers for the pass-3 writer and the record of what
stage 0 already answers.

## 1. Fixture → API conformance

| frame | view (§3) | pass (§7) | data |
| --- | --- | --- | --- |
| 52-live-error | `underDialog` | 2 | `screen.behind` = dimmed rows layer (live home, `Favourites 5`, 4 channel cards) + `screen.dialog` (`variant: 'plain'`, `icon: 'error'`) |
| 61-retro-blocked | `underDialog` | 2 | `screen.behind` = dimmed rows layer (retro row, 4 games) + `screen.dialog` (`variant: 'cover'`, `cover: 'wallpapers/city.jpg'`) |
| 60-retro-row | `rows` | 1 | 2 rows: `Continue watching 5`, `Retro 4` with `pill` |
| 53-live-playing | `livePlaying` | 3 | `screen.live` = picture + on-air + now/next + `transport: null` |

- §1 fields: `id`, `documentTitle`, `view`, `sheets`, `caption { tag, num, name, note }`.
  `52`/`53` → `sheets: ['live']`; `60`/`61` → `sheets: ['v02']` (the frames' own `<link>`
  order, `mock.css` always loaded). `53` does not link `media-playback.css`.
- §2 focus: `focus: true` + `flag` on the element that draws it (A1's shape, not the
  withdrawn object form); `weak: true` on 60's blocked card for the small half-strength
  ring; `screen.behind` carries `dimmed: true` (A2 - a boolean, never a number).
- §4 Card: `art`, `title`, `sub`, `progress`, `state`, `weak`, `focus`, `flag`,
  `variant: 'lv' | 'retro'`, plus the pass-3 additions this batch needs — `icon: 'tv'`
  (channel art), `number` (live.number, art box top-left), and the reason strings
  `reason: 'missing-core' | 'missing-bios'` that the writer turns into the retro dim
  class.
- §4 RowHead: `pill` carries 60's `Games, not emulators · reason said at cataloguing`.
- §4 Dialog: `title`, `body`, `cover`, `icon: 'error'`, `variant`, `action { label,
  focus, flag }`. `52` has no `cover` (`variant: 'plain'`); `61` has the game's own art.
- §4 ProgressBar: `value` only — 55/30/8/72 on 52, 32/68/61/15 on 60. The deferred B
  token (`--accent` → `--ink`) is a CSS edit; nothing in a fixture moves.
- §1 meta: `meta` is the hub's count, not the cards drawn — `Favourites 5` over four
  cards, `Retro 4`, `Continue watching 5`.
- `53`'s data block is `screen.live`. The API names `screen.behind` / `screen.dialog` /
  `screen.quickMenu` / `screen.widgets` but not this one; say the word if the writer
  prefers `live` at fixture top level (one-line move).

Checked against the frame HTML (throwaway script, not committed): caption tag / num /
name / note, dialog title + body + action label + flag + cover, live badge / channel /
now / next, card titles, state badges, progress widths, channel numbers, row heads +
meta + pill, art paths, and that every asset tail resolves through `assets.js` and no
card passes a key `Card.jsx` does not document (plus `icon`, `number`, `reason`).

## 2. Glyph demand (§8 A5) — one glyph

`icons.jsx` is the single writer's file; this batch asks for one glyph, the stroked TV
that stands in for a channel poster. It is the same glyph in frames 50 and 52 (frame 51
draws its channels as list rows and uses none).

**id `tv` → `TvIcon`**

```html
<svg class="lv-ico" viewBox="0 0 24 24" fill="none" stroke="currentColor"
     stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round">
  <rect x="3" y="5" width="18" height="12" rx="2"/>
  <path d="M8.5 20h7M12 17v3"/>
</svg>
```

- geometry verbatim from the frame's `<svg>`: viewBox `0 0 24 24`, `stroke-width 1.6`,
  `stroke-linecap="round"`, `stroke-linejoin="round"`, fill none; body = rounded rect
  `x=3 y=5 w=18 h=12 rx=2` + one path `M8.5 20h7M12 17v3` (the stand).
- colour is `currentColor`; live.css `.lv-ico` draws it at 62×62 in `--ink` inside the
  art box, so the glyph itself carries no size class.
- used by `Card variant: 'lv'` in `52` (4 cards) and by batch m's sibling frames 50/51's
  own cards; no other frame in this batch needs a glyph. `52`'s dialog icon is the
  existing `error` circled `!`; the top bar's Search and gear are already in `icons.jsx`.

## 3. Live chrome numbers for the pass-3 writer (frame 53)

From live.css, so the `livePlaying` view and `LivePlayer` do not have to re-derive them:

- **stage**: `inset: 0`, image `object-fit: cover`.
- **shade**: `inset: 0`;
  `linear-gradient(180deg, color-mix(in srgb, var(--bg) 58%, transparent) 0%, transparent 24%, transparent 60%, color-mix(in srgb, var(--bg) 84%, transparent) 100%)`
  — deliberately not `--mock-veil`; it follows the still.
- **on-air block**: left 88, top 64, flex, gap 18.
  - `Live` pill: `--accent` on `--accent-ink`, 20/500, letter-spacing .08em,
    uppercase, padding 6×14, radius 999, 8px `--accent-ink` dot, gap 10.
  - channel line: 34/500 title font, `--ink`, shadow `0 1px 14px rgba(0,0,0,.6)`;
    number `--ink-2` with 12px before the name.
- **strip**: left 88, right 88, bottom 88, flex, align-items flex-end,
  justify space-between, gap 40.
  - left: now title 40/500, letter-spacing −.02em, `--ink`, shadow
    `0 1px 16px rgba(0,0,0,.65)`; time 24px `--ink-2`, margin-top 8, shadow
    `0 1px 12px rgba(0,0,0,.6)`.
  - right (right-aligned): `Next` 18/450 uppercase, letter-spacing .06em, `--ink-3`;
    next title 28/500 `--ink-2`, margin-top 6, shadow `0 1px 12px rgba(0,0,0,.6)`;
    start time 20px `--ink-3`, margin-top 4.
- **no transport**: no seek bar, no pause, no subtitle or audio pills (fixture carries
  `transport: null` so a port cannot add them).

## 4. Already answered by the layer — nothing to do

- **TopBar** — defaults are what my three home frames draw (`Station`, Search,
  Settings, Online); fixtures pin only `clock: '21:15'` (§1).
- **Flag placement** — v02.css `.card.retro .flag` (top 52, clear of the reason badge)
  and mock.css `.dialog .hit .flag` (outside right, +22) follow from the class the host
  already emits; no prop, no per-frame CSS.
- **Dialog cover widths** — the frames' `.lv-fail-body` 980 / `.dlg-body` 1040 never
  bind inside the dialog's 920 px content box; no prop, no class.
- **Assets** — bare tails (`artwork/hdmi-sports.jpg`, `wallpapers/city.jpg`, …); 12/12
  resolve through `assets.js`; no `../../` in a fixture.
- **Not colour alone** — the notice carries `icon: 'error'` (circled `!`) plus text.
- **Deferred defects B-E (§5)** — none of the four fixtures carries a colour, a font
  size, a radius or a class name. B (progress `--accent` → `--ink`) shows in 52's
  channel cards and 60's Continue watching cards but is one CSS token away; C, D and E
  do not appear in these frames (no list rows, no dense screen, no switch, no lock).

## 5. Open points for the writer

1. `screen.live` as the `livePlaying` data block (§1 above) — rename if wanted.
2. `53` keeps no `topBar` field at all (rather than `topBar: null`): by §3 the view has
   no chrome, so there is nothing to switch off.
3. `52` and `61` place their dialog in `screen.dialog` per A4; the design line's note to
   me said "dialog beside screen is right", which §8 supersedes. Easy one-line move
   either way — I followed §8.

## 6. The `search` family — batch m owns it (frames 11, 11-search-keyboard)

Per API.md §9 the view and everything it draws are new files of mine:

- `src/views/SearchView.jsx` — the `search` view; reads `screen.topBar`, `screen.query`,
  `screen.row` (shared `Row` props) and `screen.keyGrid`.
- `src/components/search/QueryBox.jsx` — `{ text, caret }`.
- `src/components/search/KeyGrid.jsx` — `{ focus: { id, flag } }`; owns the QWERTY
  alphabet, the `mid` / `low` row stagger and the key spans, because the grid is fixed
  UI (PRD 14), not per-frame content — the same way the top bar owns its Search and
  Settings labels. The delete key is the character U+232B, never an icon.
- `src/components/search/icons.jsx` — `QueryGlyph`, the magnifier in the query box.
- `src/fixtures/11-search.js`, `src/fixtures/11-search-keyboard.js`.

No new stylesheet: mock.css already owns `.screen.search`, `.query-box`, `.query-box
.ico`, `.query-box .caret`, `.kb`, `.kb-row` + `mid`/`low`, `.key` + `w2`-`w5` +
`.focus`, and `.key .flag`. Nothing in the family carries a colour, a font size or a
radius, so B-E stay token switches.

**One registration for the stage-0 writer:** view name `search` →
`src/views/SearchView.jsx` in `views/index.js`. If the file-drop glob derives the key
from the file name, tell me the convention and I rename the file. No `icons.jsx` change
is requested — the query glyph is a family file, and the top bar's own copies stay
where they are.

**Measured**, because `views/index.js` upstream does not register `search` yet: I
rendered from a throwaway sibling copy of the app with only that registration patched
in (`node scripts/export.mjs 11-search 11-search-keyboard` in the copy, then deleted):

```
11-search           differing pixels 0 of 2073600, max channel delta 0
11-search-keyboard  differing pixels 0 of 2073600, max channel delta 0
2 of 2 frames identical to their reference PNG
```

Both fixtures were also re-checked against their frame HTML (caption, title, query
text, caret, two results with art / title / kind, the focus flag, the results head and
count, the 33 keys).

Also corrected here: `60-retro-row.js` moved its focused card to the §8 A1 object form
(`focus: { id: 'retro/night-racer', flag: 'Focus · OK says why' }` + `weak: true`). The
boolean form in my previous commit came from the earlier A1 text. `52` / `61` keep
`action: { label, focus, flag }` — that is `Dialog`'s own action prop, not card focus.

## 7. After the registration-by-file landing (46b9c7c → 3c865fa)

Three fixtures had drifted from what the shared layer now spells. Measured on the
registered app, `node scripts/export.mjs`:

```
11-search           differing pixels 0 of 2073600, max channel delta 0
11-search-keyboard  differing pixels 0 of 2073600, max channel delta 0
60-retro-row        differing pixels 0 of 2073600, max channel delta 0
```

- **`RowHead` takes `specTag`, not `pill`.** 60's row head came out with no pill at
  all (100526 px off) until the fixture said `specTag`.
- **`Card.variant` carries the retro reason class.** Card has no `reason` prop; its
  own comment sanctions `variant: 'retro no-bios'`, so the two blocked cards now say
  `'retro no-core'` / `'retro no-bios'` (91580 px off before that). The `reason`
  strings stay beside them as the hub's `runnable.reasonCode`, the source word for
  that class — a writer who later prefers Card to derive it from `reason` loses
  nothing.
- **live channel glyph name is `live-tv`.** Card maps `icon: 'live-tv'` to
  `.art.lv-art` + `.lv-ico`; 52's four channel cards were asking for `'tv'`, which is
  the `.row-ico` device glyph. `TvIcon` is landed, so that ask is closed.

Measured and matching: 11-search, 11-search-keyboard, 60-retro-row. Waiting on the
views that other batches own — `underDialog` (52, 61) and `livePlaying` (53) — the
fixtures are conformed and their data re-checked against the frames.
