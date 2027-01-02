# Batch c — demand list, post-adjudication

Frames: `15-quick-menu-confirm`, `07-movie-folders`, `07-movie-folders-empty`, `07-add-folder`.
Branch `design/mocks-react/c` on `origin/design/screens-2` @ `a606ea5` (`eda0614` plus pass 1).
Pass 2 (overlays + settings pages) - porting waits for pass 2's sha.

Fixtures: `docs/product/mocks/app/src/fixtures/<frame>.js`, flat, shaped like `01-home.js` and
`API.md` including §8.

## 1. Settled by `API.md`

| Phase-A ask | where it landed |
| --- | --- |
| bracket size on a focused `picker` / `qm-row` | §2: the host component knows it — the fixture names no ring |
| flag anchor per host | §2: the position belongs to the host (list row 96, quick-menu row +18, …) |
| `ListItem.icon` cannot be an element in a fixture | §4 + §8 A4: `icon: '<name>'` resolved through `icons.jsx` |
| views | §3 + §8 A3: `settings` and `quickMenu` (`screen.behind` + `screen.quickMenu { kind: 'list' \| 'confirm', heading, rows }`) |
| the quick-menu panel, and batch b's `layers` vs my `screen` | §8 A3: `behind`, not `launcher`, plus `quickMenu` — I matched batch b's keys |
| caps / page title / group heading / hint | §4: `PageHead`, `Hint`, `SpecTag`; §8 A4: the group block `{ kind: 'group', title, items, hint }` inside `items` |
| `Remove` on a source row | §8 A4: `action: { label: 'Remove' }` |
| reference PNG baseline | §1: `design/screens-2`, the `c65c88a` PNGs |
| asset tails, fixture location | §1 |

## 2. Adjudications applied to these four fixtures

- **A1 focus** — all four focused rows are now `focus: { id, flag }` (ids `movies`, `add-folder`,
  `recordings`, `cancel`), no standalone `flag` prop. **See Q-a below**: this is §8 A1 and what
  pass-1 `Card.jsx` / `01-home.js` actually do, but the covering message said the opposite.
- **A2 dim** — `screen.behind` carries `dimmed: true`, not `0.42`.
- **A4 names** — `screen.behind`, `screen.quickMenu`, `quickMenu.heading` on both kinds,
  `action: { label: 'Remove' }`, `icon: '<name>'`, the `group` block inside `items` — as written.
- **A5 glyphs** — §4 below holds the ids and the path data for the writer.

## 3. Open against `API.md`

**Q-a — A1 contradicts itself.** The message said "`focus: true` + sibling `flag` is the frozen
shape (what you followed; the object in §2 is withdrawn)". `API.md` §8 A1 says the reverse:
"A focused element carries `focus: { id, flag }` … there is **no standalone `flag` prop**. This is
what pass 1 put on `Card` and `01-home.js`, and all five batch-a frames export at 0 diff with
it." Reading the tree at `a606ea5`: `01-home.js` line 42 and pass-1 `Card.jsx` both carry
`focus: { id, flag }`, and batch a's `03-no-sources.js` does too. I followed §8 and the shipped
code. If the message was the intent, it is a one-line revert on four rows — tell me.

**Q-b — `hint` shape.** §8 A4 lists `hint: { text, variant: 'dev-hint' }`. My three page hints
out of `07-movie-folders` and `07-add-folder` are the plain `.hint` copy, exactly like batch a's
`03-no-sources` and batch d's `07-add-folder-empty` / `13-plugins`, so they stay plain strings.
If every `hint` must be an object, say so and I wrap them.

**Q-c — `sheets: []`.** Added explicitly to all four, as batch a does, to state that these
frames link nothing beyond `mock.css`; the template `01-home.js` at this base carries no `sheets`
key. Tell me if the writer prefers it omitted.

**Q-d — focus id scheme.** Mine are element-scoped without a prefix (`movies`, `add-folder`,
`recordings`, `cancel`), following batch a's `add-content`. If the walkthrough wants a namespaced
id (`source/movies`, `quick-menu/cancel`), name the scheme and I will apply it.

## 4. Glyphs for `icons.jsx` (A5)

Both 24×24, `stroke-width 1.8`, `stroke-linecap round`, `stroke-linejoin round`, `fill none`,
`--ink-3` inside a row:

- **`folder`** — `<path d="M3 7h7l2 3h9v9H3z"/>` — the three `picker` rows on `07-add-folder`
- **`folder-plus`** — the same path plus `<path d="M12 13h6M15 10v6"/>` — the `Add folder` entry
  row on both `07-movie-folders` frames

My fixtures name them `icon: 'folder'` / `icon: 'folder-plus'`.

## 5. Row geometry the writer needs (no fixture carries any of it)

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

## 6. Rule 4

No fixture in this batch carries a colour, a font size or a radius (checked mechanically), nor a
geometry number CSS owns. The two deferred items my frames touch are tokens now in `mock.css`
(`--progress-fill`, `--row-surface` / `--row-border` / `--row-radius`, pass 1): **B** the four
progress bars on `15-quick-menu-confirm` (the fixture carries `progress: 32/68/61/74`), **C** the
framed list rows (my three `07-*` frames name the variant, never the box).

## 7. Checks

Run: `export default` + `id` == file name for all four; every caption field, the `documentTitle`
and every text node of the four screens compared against the source `.html`. Not run: export and
pixel diff — pass 2 has not landed (`src/views/index.js` at `a606ea5` still has `rows` only, and
`QuickMenu` / `PageHead` / `Hint` / the two glyphs do not exist yet). Once the pass-2 sha arrives
I port and report the differing-pixel count per frame (`node scripts/export.mjs --frame <id>`,
§8 A6).
