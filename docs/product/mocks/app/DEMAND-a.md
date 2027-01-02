# Batch a — demand list

Frames: **01-home-offline**, **02-same-title**, **03-no-sources**, **04-game-states**.
Fixtures: `app/src/fixtures/<frame>.js` — all four are `view: 'rows'`, frozen format
(`API.md` @ `1e6c146`), no colour, font size, radius or geometry in the data.

## Where they stand

Exported on `1e6c146` (the `rows` view / `Card` as they stood before pass 1):

| frame | differing pixels | max delta | difference box | what is missing |
| --- | --- | --- | --- | --- |
| 01-home-offline | 4546 | 232 | x 108..289, y 214..238 | the `Focus · OK does nothing` pill |
| 02-same-title | 1446 | 225 | x 108..165, y 214..238 | the `Focus` pill |
| 03-no-sources | 274041 | 233 | x 500..1419, y 386..709 | the empty-state entry card |
| 04-game-states | 1446 | 209 | x 108..165, y 214..238 | the `Focus` pill |

The box is the missing pill (and, on 03, the whole `.entry` panel) — nothing else
moved. All four pass the fixture-vs-frame-HTML check; they were byte-identical
before the fixtures moved to the frozen focus shape (`focus: { id, flag }`).

## Pass 1 needs from the shared layer

1. **`focus: { id, flag }` (API §2)** — draw the pill from `focus.flag`. Today's
   `Card` reads a separate `flag` prop, which is why the three pills are the only
   diff on 01 / 02 / 04.
2. **`screen.empty` in the `rows` view (API §7)** — 03 has `rows: []` plus
   `empty: { title, body, hint, focus: { id, flag } }`; today `RowsView` draws
   nothing for it. That is `EntryCard`.

Everything else batch a needed is already in the layer: `inert` / `loading`,
`weak`, `brackets`, `same`, `inertTag`, `state` badge, `download`, `play`,
`Screen variant: 'games'`, plain `TopBar` with `net.online: false`.

## Shape decisions taken here (say the word and I change them)

- **Focus id carries the row**: `continue:dune-part-two` (02's point), `add-content`
  for the entry card.
- **Card state is the two booleans** `inert` / `loading`, because `state` is already
  the short reason badge's prop (`Not installed`, `Downloading 42%`). So 04's
  "ready | inert | loading" is `neither` / `inert: true` / `loading: true`.

## Recorded, not blocking

- **B: progress fill.** `.prog i` is `--accent` today, target `--ink`. Fixtures
  carry only the 0-100 value; the colour stays a token (API §5).
- **`kind="download"` has no value.** `mock.css` hardcodes `.dl i { width: 42% }`
  while the badge is the separate string `Downloading 42%`. The frame matches
  today; a real download would need the number (API §4 gives `ProgressBar` a
  `value` and a `kind`, so this is likely already covered).
- **04's ring on unfocused cards** stays `brackets: true` + `weak: true` — a
  component prop, never CSS or fixture geometry. `60-retro-row` does not draw
  that mark; the PNG is the gate here.
- **`sheets: []`** on all four (only `mock.css`, as `01-home`).
- **`app/README.md` State** still says only `01-home` is ported.
