# Batch a — demand list

Frames: **01-home-offline**, **02-same-title**, **03-no-sources**, **04-game-states**.
Fixtures: `app/src/fixtures/<frame>.js` — all four are `view: 'rows'`, frozen format
(`API.md` @ `eda0614`, §8 adjudications applied), no colour, font size, radius or
geometry in the data.

## Where they stand

`node scripts/export.mjs --frame <id>` on `eda0614` (the layer before pass 1):

| frame | differing pixels | max channel delta | PNG |
| --- | --- | --- | --- |
| 01-home-offline | **0** of 2073600 | 0 | byte-identical |
| 02-same-title | **0** of 2073600 | 0 | byte-identical |
| 04-game-states | **0** of 2073600 | 0 | byte-identical |
| 03-no-sources | 274041 of 2073600 | 233 | box x 500..1419, y 386..709 |

All four pass the fixture-vs-frame-HTML check.

## Pass 1 still owes one thing

- **`screen.empty` in the `rows` view (EntryCard, API §3 / §8 A3).** 03 is
  `view: 'rows'`, `rows: []`, `screen.empty = { title, body, hint, focus: true,
  flag: 'Focus' }`. Today `RowsView` draws nothing for it, so the diff box is the
  whole `.entry` panel - nothing else on that frame moved.

Everything else batch a needed is in the layer: `focus: true` + `flag`, `inert` /
`loading`, `weak`, `brackets`, `same`, `inertTag`, `state` badge, `download`,
`play`, `Screen variant: 'games'`, plain `TopBar` with `net.online: false`.

## A1 applied

`focus: { id, flag }` is withdrawn (`§8 A1`); the four fixtures now carry
`focus: true` with a sibling `flag`, and the row scope is which card carries it
(12.0·2's Continue watching copy is focused, its All copy is not). No focus ids
anywhere.

## Shape decisions left, for the writer's word

- **Card state is the two booleans** `inert` / `loading`, because `state` is
  already the short reason badge's prop (`Not installed`, `Downloading 42%`). So
  04's "ready | inert | loading" is `neither` / `inert: true` / `loading: true`.
- **03's `screen.empty` shape** `{ title, body, hint, focus, flag }` - not spelled
  out in §3/§8; I will follow the `EntryCard` props the writer lands.

## Recorded, not blocking

- **A6 CLI**: `§8 A6` documents `node scripts/export.mjs --frame <id> [...]` (all
  fixtures when no id is given); today's script reads a single id after `--frame`
  and defaults to `01-home`. I exported the four one id at a time; not mine to
  change.
- **B: progress fill.** `.prog i` is `--accent` today, target `--ink`. Fixtures
  carry only the 0-100 value; the colour stays a token (API §5).
- **`kind="download"` has no value.** `mock.css` hardcodes `.dl i { width: 42% }`
  while the badge is the separate string `Downloading 42%`. The frame matches
  today; §4 gives `ProgressBar` a `value`, so a real download is covered.
- **04's ring on unfocused cards** stays `brackets: true` + `weak: true` - a
  component prop, never CSS or fixture geometry. `60-retro-row` does not draw
  that mark; the PNG is the gate here.
- **`sheets: []`** on all four (only `mock.css`, as `01-home`).
- **`app/README.md` State** still says only `01-home` is ported.
