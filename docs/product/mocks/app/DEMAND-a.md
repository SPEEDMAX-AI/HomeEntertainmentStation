# Batch a — demand list

Frames: **01-home-offline**, **02-same-title**, **03-no-sources**, **04-game-states**.
Fixtures: `app/src/fixtures/<frame>.js` — all four are `view: 'rows'`, frozen format
(`API.md` @ `a606ea5`), no colour, font size, radius or geometry in the data.

## Where they stand

`node scripts/export.mjs 01-home 01-home-offline 02-same-title 03-no-sources 04-game-states`
on `a606ea5` (pass 1):

| frame | differing pixels | max channel delta |
| --- | --- | --- |
| 01-home (the gate) | 0 of 2073600 | 0 |
| 01-home-offline | **0** of 2073600 | **0** |
| 02-same-title | **0** of 2073600 | **0** |
| 03-no-sources | **0** of 2073600 | **0** |
| 04-game-states | **0** of 2073600 | **0** |

5 of 5 frames identical to their reference PNG. All four fixtures also pass the
fixture-vs-frame-HTML check. Batch a has nothing open.

## What pass 1 supplied

- `focus: { id, flag }` on `Card` / `EntryCard` (A1 as finally adjudicated), with
  the id carrying its row: `continue-watching/dune-part-two`,
  `recently-played/harbor-run`; 03's entry is `add-content`. No standalone `flag`
  prop.
- `screen.empty` in the `rows` view - `EntryCard { title, body, hint, focus }`
  (12.0·3), so `rows: []` plus one entry card.
- The rest batch a drew was already there: `inert` / `loading`, `weak`,
  `brackets`, `same`, `inertTag`, `state` badge, `download`, `play`,
  `Screen variant: 'games'`, plain `TopBar` with `net.online: false`.
- `export.mjs` takes frame ids and prints one line per frame.

## Fixture conventions batch a settled on

- **`sheets` is omitted** when a frame links nothing but `mock.css` (as the
  template `01-home.js` does); all four omit it.
- **Card state stays the two booleans** `inert` / `loading`, because `state` is
  the short reason badge's prop (`Not installed`, `Downloading 42%`). 04's
  "ready | inert | loading" row is `neither` / `inert: true` / `loading: true`.
- **04's half-strength ring on unfocused cards** is `brackets: true` + `weak:
  true` — a component prop, never CSS or fixture geometry. `60-retro-row` does not
  draw that mark; the reference PNG is the gate here.

## Deferred defects B-E (API §5) — untouched by batch a

- **B**: `.prog i` fill is `--progress-fill` (`var(--accent)` today, `var(--ink)`
  later). The fixtures carry only the 0-100 value, never a colour.
- **D**: no type size anywhere in the data.
- **`kind="download"`** is the boolean `download: true`; the bar's width and the
  `Downloading 42%` badge are the hub's words and mock.css, not fixture numbers.

## Note for the index page

`app/README.md` State still names `01-home` as the only ported frame; the four
batch-a frames are 0-diff and can join it.
