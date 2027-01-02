# Batch n - fixtures and demand (frames 80, 81, 82, 90, 91, 92)

Branch `design/mocks-react/n`, rebased onto `origin/design/screens-2` (`1e6c146` +
`eda0614`, the API adjudications). Fixtures are at
`docs/product/mocks/app/src/fixtures/<frame>.js` in the `01-home.js` template's shape and
follow `API.md` (sections 1-8). No colour, font size or radius in any fixture.

Pass assignment: **pass 2** for 80/81/82/90/92 (`rows`, `underDialog`, `switched`),
**pass 3** for 91 (`files`). Nothing ported yet, no export run - waiting for the pass-2
sha.

## 1. The six fixtures

| Frame | `view` | Shape | Focus data |
| --- | --- | --- | --- |
| 80 | `rows` | top bar + `Continue watching` + `Inputs` (icon cards) + `hint` (`in-hint`) | card 1 `focus: true, flag: 'Focus'`; card 3 `inert, brackets, weak, state` |
| 81 | `underDialog` | `behind` = rows layer (top bar + `Inputs`) + `dialog { variant: 'plain', icon: 'error' }` | `action { label: 'Back', focus: true, flag: 'Focus' }` |
| 82 | `switched` (see re-raise 1) | bare screen, one centred notice, no top bar | none |
| 90 | `rows` | top bar + `Continue watching` + `Files` (icon cards), **no hint** | card 1 `focus: true, flag: 'Focus'` |
| 91 | `files` | bare screen: `page { caps, title }` + 5 FileListRows + `hint` (`fl-hint`) | row 1 `focus: true, flag: 'Focus · OK opens'`; row 5 `inert, brackets, weak, state` |
| 92 | `underDialog` | `behind { view: 'files', page, rows }` (no hint, no focus) + `dialog { variant: 'plain', icon: 'error' }` | `action { label: 'Back', focus: true, flag: 'Focus' }` |

## 2. Sharing in this batch

- **80 / 90** are one home skeleton: identical `Continue watching` row (four media
  cards, `meta` 5) plus one icon-card row with a `specTag`. Only the glyph changes
  (`hdmi-port` vs `folder`). 80 has a hint, 90 has none.
- **80 / 81** carry the same `Inputs` row content and glyph.
- **81 / 92** are the same `plain` failure dialog; only the behind and the copy differ.
- **91 / 92**: 92's behind **is** 91's `files` page (same five rows, minus the hint).
- **82** shares only the caption and the `hdmi-port` glyph.

## 3. Settled by API.md (my earlier asks, mapped)

| Earlier ask | Settled in |
| --- | --- |
| Icon card for input and folder rows (one component) | §4 new **`IconCard`** (pass 2), `icon: '<name>'` (A4); fixture cards are `{ icon, title, focus, flag, inert, state, brackets, weak }` |
| File list row, framing from tokens (item C) | §4 **`FileListRow`** (pass 3); framing from `--row-*` tokens (§5 C), so the v0.3 unframing is one CSS edit and nothing is in the fixture |
| No-cover failure dialog (81/92) | §4 **`Dialog`** `variant: 'cover' | 'plain'`, `icon: 'error'`, `title`, `body`, `action`; fixtures use `variant: 'plain'` |
| Focus / weak ring rules | §2 + **A1**: `focus: true` + sibling `flag`, `weak` / `brackets` for the half-strength mark; behind an overlay no ring, no weak, no flag |
| Behind layer dimming | §2 + **A2**: `dimmed: true` boolean, `Screen.dim` takes `filter: brightness(.42)` from mock.css; the 60 px offset on 92 is a view prop, not a fixture number |
| `specTag` in the row head | §4 `RowHead` `specTag` (written as `specTag` in 80/90; the current `Row.jsx` / `RowHead.jsx` at this sha still call it `pill` - the writer's pass) |
| Hint under the rows / under the list | A4 `hint: { text, variant }`; 80 `in-hint` (v02.css), 91 `fl-hint` (v02.css), both from the frames' own classes |
| Glyphs: HDMI port, folder, document | A5: listed below with exact paths for the writer to land in `icons.jsx` per pass |
| Asset prefix | §1: tails under `artwork/...` resolved by `assets.js` - fixtures already use tails |
| Dialog `body` / `action` | §4 + A4: `body`, `action { label, ... }`; fixtures use `body` and `action.label` |

### Glyphs to land (A5)

| glyph id | where | path(s) - 24x24, `stroke-width` 1.7, round caps/joins |
| --- | --- | --- |
| `hdmi-port` | 80/81 cards 62 px; 82 notice 96 px | `M3.5 9.5h17v5a2.5 2.5 0 0 1-2.5 2.5H6a2.5 2.5 0 0 1-2.5-2.5z` + `M7.5 9.5V6.5M12 9.5V6.5M16.5 9.5V6.5` |
| `folder` | 90 cards 62 px; 91/92 rows 30 px | `M3 7h7l2 3h9v9H3z` |
| `file` | 91/92 rows 30 px | `M6 3h8l4 4v14H6z` + `M14 3v4h4` |

Already in `icons.jsx` with the frames' own paths: search, gear, error `!`. The row
chevron `›` is text (U+203A) in `.go`, not an SVG.

## 4. Re-raised against API.md

### R1. Frame 82 has no view and no component in the frozen API

API.md lists 18 view names (section 3 and A3) and the union components (§4); none of
them covers 82. The frame is `<div class="screen bare in-switched">` with a `.sw-box`
holding `.sw-ico` (96 px, `--ink-3`), `h1.sw-title` ("Switched to PlayStation 5") and
`p.sw-back` ("Press Back to come home") - all four rules are already in `v02.css`.
Nothing else is on the screen: no top bar, no rows, no focus.

Ask: a view (my fixture names it `switched`) with `screen: { icon, title, message }`, or
the name you prefer - and whether `Screen`'s `variant` carries `'bare in-switched'` or
the view sets it. `message` is a placeholder name for the second line.

### R2. The `files` view is a bare screen - API.md section 3 says "top bar"

`files | 91 | top bar, folder file list` (section 3). Frame 91 has **no**
`<header class="tv-top">`: it is `<div class="screen bare">` with `.caps` (`Files`),
`h1.page-title` (`USB drive`), `.fl-list` and `<p class="hint fl-hint">`. 92's behind
is the same page, again with no header. `NOTES-files.md` says the same ("no
breadcrumb/back bar: only the `Files` caps + the folder name as the page title").

The frame is the reference: the `files` view should draw a bare screen (no top bar), and
`PageHead` for `caps` + `title`. My fixture 91 carries `screen.variant: 'bare'` to say
so explicitly.

### R3. `files` view fields and `FileListRow` prop names are not spelled out

API.md does not name the `files` view's data fields or `FileListRow`'s props (pass 3).
These are what the two fixtures assume, so the writer can adopt or rename them at
pass 3:

- 91: `screen: { variant: 'bare', page: { caps, title }, rows: [...], hint: { text, variant: 'fl-hint' } }`
- 92: `screen.behind: { view: 'files', page: { caps, title }, rows: [...] }` (no hint)
- row: `{ icon: 'folder' | 'file', label, go: '›', focus, flag, inert, brackets, weak, state }`
  - `label` follows `ListItem` / `SetRow`; `go` is the chevron text (present on the four
    openable rows, absent on the inert one); `state` is the inline reason pill
    (`Can’t preview`) at the row end; `inert` dims the label; `brackets` + `weak` draw
    the small half-strength ring on the unfocused inert row (the same pair `Card` uses
    per A1 - `ListItem` today rings only when `focus` is true).

## 5. Corpus details the port must keep

- 80/90: `Continue watching` has `meta` 5 with 4 cards drawn (A1: the snapshot keeps 5).
- 90 has no hint; 81's behind has no `specTag`; 92's behind has no hint; 81/92's behind
  carries no `focus`, `brackets`, `weak`, `flag` at all.
- Apostrophes verbatim: `’` (U+2019) in badges and dialog titles (`Can’t switch`,
  `Can’t preview`, `Can’t switch to Nintendo Switch`, `Can’t preview this file`),
  straight `'` in `device's`, `select_input's`, `TV's`. `·` (U+00B7) in pills and flags,
  `—` (U+2014) in caption notes and screen names, `›` (U+203A) in rows.
- Deferred looks stay in CSS/tokens, never in fixtures: progress-bar fill (`.prog i`,
  item B) and list-row framing (`--row-*`, item C). No fixture here names a colour, size
  or radius.

## 6. What I did not do

No component or view code, no shared-file edits (`app/src/components/**`,
`app/scripts/**`, `mock.css` untouched), no `export` run - porting starts when the
pass-2 sha arrives, and 91 waits for pass 3.
