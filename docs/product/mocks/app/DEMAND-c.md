# Batch c — component demand list

Frames: `15-quick-menu-confirm`, `07-movie-folders`, `07-movie-folders-empty`, `07-add-folder`.
Branch `design/mocks-react/c`, rebased onto `origin/design/screens-2` @ `40d6fd9`.

Fixtures: `docs/product/mocks/app/src/fixtures/<frame>.js`, flat, shaped like `01-home.js`, with
their text checked against the source `.html` verbatim (see the end of this file).

This version is written **against the stage-0 components** (their real prop names), so it says
what is already covered and what still blocks these four frames from hitting diff 0. Nothing here
is a request to change a design value.

## 1. What stage 0 already covers

| Frame | Uses | Status |
| --- | --- | --- |
| `15-quick-menu-confirm` | `TopBar` (wordmark, search, settings, net, clock), `Row`, `RowHead` (title + numeric meta), `Card` (`art`, `title`, `progress`), `ProgressBar`, `FocusRing` | covered by `RowsView` except the overlay layer |
| `07-movie-folders` | settings page shell + `ListItem` `folder` x2 + `ListItem` `set-row` x1 | needs a settings-page view (G4) |
| `07-movie-folders-empty` | same page, `group: null`, one `ListItem` `set-row` focused | needs the same view |
| `07-add-folder` | `ListItem` `picker` x3 + a hint line | needs the same view, and the small bracket (G1) |

Props the fixtures already use as the components document them: `TopBar.wordmark / search /
settings / net / clock`, `RowHead.title / meta`, `Card.art / title / progress`,
`ListItem.variant / label / sub / subError / go / flag / focus / standalone`. The caption uses
`Caption`'s `tag / num / name / note`.

`sheets` is absent from all four: they link only `mock.css`.

## 2. Blocking gaps

### G1 — `ListItem` draws the wrong bracket on `picker` and `qm-row`

`ListItem.jsx` renders `<FocusRing size={weak ? 'sm' : 'lg'} />`. The frames draw the **small**
bracket (`bk`, 15 px arms) on `.picker.focus` (`07-add-folder`) and on `.qm-row.focus`
(`15-quick-menu-confirm`), and the **large** one (`bk bk-lg`) on `.folder.focus` and
`.set-row.focus`. So a focused picker/quick-menu row currently gets 32 px arms where the PNG has
15 px.

Ask: a prop (e.g. `ring: 'sm' | 'lg'`, defaulting to `weak ? 'sm' : 'lg'` so no other frame
changes), or derive it from `variant`. Either way it belongs to the component — the fixture must
not carry it.

### G2 — `ListItem.icon` cannot be fed by a fixture

The prop is documented as "a row icon element, e.g. the `.row-ico` svg" — a React element, which a
fixture must not contain. Ask: take a glyph id (`icon: 'folder' | 'folder-plus'`) and resolve it in
the component, or let the view map the id.

Glyphs my frames need that `icons.jsx` does not have yet (copy the frame's own `<svg>`; both are
24×24, `stroke-width 1.8`, `stroke-linecap/linejoin round`, `--ink-3` in a row):

- `folder` — `<path d="M3 7h7l2 3h9v9H3z"/>` — the three `picker` rows on `07-add-folder`
- `folder-plus` — the same path plus `<path d="M12 13h6M15 10v6"/>` — the `Add folder` entry row
  on both `07-movie-folders` frames

### G3 — the `Remove` action button

The `folder` rows carry `.btn.btn-secondary.remove` (`07-movie-folders` x2): a secondary button,
62 px tall, padding 0 24, overridden by mock.css to Instrument Sans 500 22 px / letter-spacing 0.
There is no `Button` component in `app/src/components`, and `ListItem`'s `children` slot would put
the markup in the view. Ask either way:

- a `Button` primitive (`kind: 'btn-secondary'`, extra class `remove`), or
- a `ListItem` prop — my fixtures write `action: { label: 'Remove' }` — that renders the trailing
  button in the row. `mock.css` already owns `.remove`'s size and the `.remove .flag` anchor
  (left 100 %, centred, margin-left 18) for the focus-on-button case.

### G4 — two views

- **`settings-page`** (three of my four frames): `caps` (kicker, standalone or breadcrumb-shaped),
  `title` (`.page-title`, Instrument Sans 500 52 px), an optional `group`
  (`{ title, rows, hint }` — heading is Instrument Sans 500 26 px natural case, **not** `RowHead`),
  `rows` (ListItem props, entries after the group), and a `hint` line (`.hint`, 22 px `--ink-2`).
  `group: null` is a valid page (`07-movie-folders-empty`).
- **`rows-overlay`** (for `15-quick-menu-confirm`): the `RowsView` body drawn inside `.behind`
  (mock.css: inset 0, padding 148 88 0, the same veil + wallpaper, `filter: brightness(0.42)`) with
  the overlay panel on top. `RowsView` has no overlay slot and `.behind` is unused by the app
  today. The dim value lives in `.behind`; the fixture carries only `overlay`.

The two view names in my fixtures are **provisional** — say what the frozen API calls them and
I rename.

### G5 — the quick-menu panel (shared with batch b)

`.quick-menu.t-panel` has no component: 460 px wide, `right: 88px`, vertically centred, padding
26px 24px 24px, `--panel` + 20 px blur + 1 px `--panel-border`, radius 18 px; inside it a `.caps`
heading (20 px, `--ink-3`, block, padding 0 10px 16px) and the `qm-row` ListItems. **`Dialog` is
not this** — it is the centred 1040 px notice.

Two states share the panel: batch b's `15-quick-menu` (four rows under the heading `Quick menu`)
and mine (`heading: 'Restart?'` plus two rows). One panel component with `{ heading, rows }`
covers both.

**Cross-batch note:** batch b's `15-quick-menu` fixture puts the same launcher in a `layers`
array (`{ kind: 'quickMenu', heading, rows }`), mine puts the launcher in the template's
`screen.{topBar, rows}` and the panel in `screen.overlay`. Both describe one screen family —
please pick one shape at the freeze so the two frames do not port differently. My keys are
`screen.rows` (unchanged template) + `screen.overlay { kind, heading, rows }`.

## 3. Row geometry, kept here so nobody re-derives it from mock.css

| | source row (`.folder`) | entry row (`.set-row.standalone`) | candidate row (`.picker`) |
| --- | --- | --- | --- |
| frames | `07-movie-folders` x2 | `07-movie-folders`, `07-movie-folders-empty` | `07-add-folder` x3 |
| height | min 104 | min 104 | 88 |
| top margin | 34 | 40 | 12 |
| padding | 0 28 | 0 28 | 0 26 |
| leading icon | none | 30 px `folder-plus`, gap 22 | 26 px `folder`, gap 16 |
| label | 32 px serif | 28 px Instrument Sans 500 | 30 px serif |
| second line | 20 px `--ink-2` / `--status-err-ink` | 20 px serif `--ink-2` | none |
| trailing | `Remove` button 62 px | `›` 24 px `--ink-3` | none |
| bracket | `bk bk-lg` | `bk bk-lg` | `bk` |
| flag anchor | above the row, left 0, top −36 | inside, right 96 | inside, right 26 |

The flag pill text is data (`'Focus'`, `'Focus · OK removes it'`); its geometry per variant is
mock.css and already correct there. The quick-menu choice takes the small bracket and its flag
sits outside the row's right edge.

## 4. Known-wrong switches (rule 4) — nothing needed from these fixtures

The frames touch two of the items you deferred to v0.3, and both are CSS in `mock.css`, not data:

- **accent progress bars** (`15-quick-menu-confirm`, 4 bars): the fixture carries `progress: 32`
  etc. only; `.prog i { background: var(--accent) }` is mock.css. If a token or a `Card` prop
  switches it, this fixture needs no change.
- **framed list rows** (the three `07-*` frames): the box, border and radius are `.folder` /
  `.set-row` / `.picker` in mock.css. The fixture names the variant, never a colour, radius or
  size.

No fixture in this batch carries a colour, a font size or a radius.

## 5. Resolved

- **Reference baseline**: `origin/design/screens-2` (`40d6fd9`). My Phase-A question stood —
  `15-quick-menu-confirm.png` differs between `origin/dev` and `design/screens-2` because of the
  P0-5 row-head rule. The row heads in my fixture are data (`title: 'Continue watching'`,
  natural case); the voice is `.row h2` / `.meta` in mock.css, so the fixture is right on either
  tree. My exported PNG will be compared against the `c65c88a` PNG.
- **Asset paths**: `assets.js` settles it — the fixture uses the frame's path tail
  (`artwork/dune-part-two.jpg`, `wallpapers/city.jpg`).
- **Fixture format and location**: `app/src/fixtures/<frame>.js`, flat, per the published template.

## 6. Not verified in this step

Phase B is gated, so nothing was exported and nothing was diffed. What was run: ESM syntax check on
all four fixtures; a script comparing every caption field and every text node of the four screens
against the source `.html`; and a check that each export has `id` equal to its file name (the
registry keys on it). The `frame.view` names above resolve to nothing in `views/index.js` today,
which is the documented behaviour in `App.jsx` (the app prints which view is missing) rather than
a crash — the rows frames stay untouched.
