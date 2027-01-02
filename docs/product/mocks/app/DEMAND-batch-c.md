# Batch c — demand list, status after the API freeze

Frames: `15-quick-menu-confirm`, `07-movie-folders`, `07-movie-folders-empty`, `07-add-folder`.
Branch `design/mocks-react/c` on `origin/design/screens-2` @ `1e6c146`. Pass 2 (overlays + settings
pages).

Fixtures: `docs/product/mocks/app/src/fixtures/<frame>.js`, flat, shaped like `01-home.js` and the
frozen `API.md`. This list is now the **delta** against `API.md`: §1 what it settled, §2 what is
still open (six small items), then the row geometry the writer needs and the rule-4 statement.

## 1. Settled by `API.md`

| Phase-A ask | where it landed |
| --- | --- |
| bracket size on a focused `picker` / `qm-row` | §2: "`ring` size needs no field: the host component knows it" — the fixture names no ring |
| flag anchor per host | §2: the position belongs to the host component (list row 96, quick-menu row +18, …) |
| `ListItem.icon` cannot be an element in a fixture | §4: the three list-row shapes + `icons.jsx` as the additive shared file — fixtures name glyph ids |
| the settings-page and overlay views | §3: `settings` and `quickMenu` (with `kind: 'list' \| 'confirm'`) |
| the quick-menu panel, and batch b's `layers` vs my `screen` | §3/§4: `QuickMenu`, 460 px rail, `screen.behind` + `screen.quickMenu` — I matched batch b's keys |
| caps / page title / group heading / hint | §4: `PageHead`, `Hint`, `SpecTag` |
| which PNG is the reference (`origin/dev` vs `screens-2`) | §1: `design/screens-2`, the `c65c88a` PNGs |
| asset path tails | §1: `artwork/x.jpg`, `wallpapers/city.jpg` |
| fixture format and location | §1: `app/src/fixtures/<frame>.js`, flat |

## 2. Re-raised against `API.md`

**R1 — the `focus` shape.** §2 writes `focus: { id, flag }`; the template `01-home.js` at
`1e6c146` (unchanged since `40d6fd9`, line 42) and batch d's fixtures both write `focus: true,
flag: 'Focus'` on the element. My four fixtures follow the template, because `01-home` has to
keep exporting. Which form is the writer implementing?

**R2 — `dimmed` on the launcher layer.** §2 says the whole launcher layer carries
`dimmed: 0.42`. Batch b's `15-quick-menu` writes `screen.behind` with **no** `dimmed` field, and
it is the `kind: 'list'` state of the same panel. I put `dimmed: 0.42` on `screen.behind` as §2
says, so the same panel's two states currently disagree in the data. Either the field is read or
`behind` is always dimmed — say which, and b and c will match.

**R3 — the source row's `Remove` button.** §4 names icon / label / sub / chevron / tag /
standalone for `SetRow` and "source/picker row (07)", but says nothing about the trailing action
button. Both `07-movie-folders` source rows draw `.btn.btn-secondary.remove` (62 px tall,
mock.css overrides it to Instrument Sans 500 22 px, `.remove .flag` anchor outside-right). My
fixtures write `action: { label: 'Remove' }`. Is that a `ListItem` prop the writer adds, or a
`Button` primitive the view supplies? Either is fine — the fixture keeps `action`.

**R4 — the `settings` page keys, and one group block.** Batch d (64 `07-add-folder-empty`, 13,
14) uses flat `breadcrumb` / `pageTitle` / `items` / `hint` for the same `settings` view, so I
matched those names — one implementation then serves both batches. My one addition is a group
block inside `items` for `07-movie-folders`:

```js
items: [
  { kind: 'group', title: 'Movie folders', items: [ /* source rows */ ], hint: '…' },
  { variant: 'set-row', standalone: true, … },
]
```

That is the "Movie folders" heading — `.group h3`, Instrument Sans 500 26 px natural case, not a
`RowHead` — with its two source rows and the hint that sits **inside** the group, above the
`Add folder` row. `07-add-folder` has a page-level `hint` instead, and `07-movie-folders-empty`
has neither. If the writer would rather have a page-level `group: { title, items, hint }`
sibling of `items`, my three fixtures change in one line each.

**R5 — two glyphs for `icons.jsx`** (the additive shared file; I do not edit it):

- `folder` — `<path d="M3 7h7l2 3h9v9H3z"/>` — the three `picker` rows on `07-add-folder`
- `folder-plus` — the same path plus `<path d="M12 13h6M15 10v6"/>` — the `Add folder` entry row
  on both `07-movie-folders` frames

Both drawn 24×24, `stroke-width 1.8`, round caps and joins, `--ink-3` inside a row. My fixtures
name them `icon: 'folder'` / `icon: 'folder-plus'`.

**R6 — the confirm panel's heading.** §4 gives `QuickMenu` (460 px rail, list + confirm) but not
what the confirm state carries above its two rows. The frame draws `Restart?` in the same `.caps`
slot the list state uses for `Quick menu`, so my fixture writes `heading: 'Restart?'` on both
kinds. Confirm that is the prop.

## 3. Row geometry the writer needs (no fixture carries any of it)

| | source row (`.folder`) | entry row (`.set-row.standalone`) | candidate row (`.picker`) |
| --- | --- | --- | --- |
| frames | `07-movie-folders` x2 | `07-movie-folders`, `07-movie-folders-empty` | `07-add-folder` x3 |
| height | min 104 | min 104 | 88 |
| top margin | 34 | 40 | 12 |
| padding | 0 28 | 0 28 | 0 26 |
| leading icon | none | 30 px `folder-plus`, gap 22 | 26 px `folder`, gap 16 |
| label | 32 px serif | 28 px Instrument Sans 500 | 30 px serif |
| second line | 20 px `--ink-2`, `--status-err-ink` for `Error` | 20 px serif `--ink-2` | none |
| trailing | `Remove` button 62 px | `›` 24 px `--ink-3` | none |
| bracket | `bk bk-lg` | `bk bk-lg` | `bk` |
| flag anchor | above the row, left 0, top −36 | inside, right 96 | inside, right 26 |

The quick-menu choice takes the small bracket with its flag outside the row's right edge
(§2 `+18`). All of this is mock.css today.

## 4. Rule 4

No fixture in this batch carries a colour, a font size or a radius (checked mechanically), nor a
geometry number CSS owns. The two deferred items my frames touch are tokenised per §5 and need
nothing from the data: **B** progress bars (four in `15-quick-menu-confirm` — the fixture carries
`progress: 32/68/61/74`), **C** the framed list rows (my three `07-*` frames name the variant,
never the box).

## 5. Checks

Run: `export default` + `id` == file name for all four; every caption field, the `documentTitle`
and every text node of the four screens compared against the source `.html`. Not run: export and
pixel diff — pass 2 has not landed (`src/views/index.js` at `1e6c146` still has `rows` only, and
`QuickMenu` / `PageHead` / `Hint` / the two glyphs do not exist yet). Once the pass-2 sha arrives
I port and report the differing-pixel count per frame.
