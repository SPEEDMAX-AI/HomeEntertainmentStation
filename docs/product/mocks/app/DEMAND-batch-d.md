# Batch d — quickMenu + stage family (rebased onto the integration tip)

**Base:** `origin/design/screens-2` @ `26cfc72` (integration tip: pass 2 views,
rows `screen.widgets`, settings view + Switch, file-drop view registration).
**Branch:** `design/mocks-react/d`.
**Owned family (API.md §9):** `quickMenu` (15-quick-menu, 15-quick-menu-confirm) and
`stage` (05-playback).

---

## 1. Files this batch adds (new files only — no shared file touched)

| File | What it is |
| --- | --- |
| `src/views/QuickMenuView.jsx` | the `quickMenu` view: `Screen` → `Behind` + `QuickMenu` |
| `src/views/StageView.jsx` | the `stage` view: `Screen` → `.stage` image |
| `src/components/quickMenu/Behind.jsx` | the dimmed launcher layer under the panel (shared `TopBar` + `Row`/`Card`, read-only) |
| `src/components/quickMenu/QuickMenu.jsx` | the 460 px right-rail panel: `.caps` heading + `.qm-row` rows, `FocusRing` + `flag` on the focused row |
| `src/fixtures/05-playback.js` | `view: 'stage'`, `screen.stage` |
| `src/fixtures/15-quick-menu.js` | `view: 'quickMenu'`, `screen.behind` + `screen.quickMenu { kind: 'list', heading, rows }` |
| `src/fixtures/15-quick-menu-confirm.js` | same, `kind: 'confirm'`, `heading: 'Restart?'` |
| `src/fixtures/09-plugin-on.js`, `10-plugin-off.js` | the home frames with the plugin on (dense, tab + widget) / off |
| `src/fixtures/07-add-folder-empty.js` | the Add folder page with no candidates |

`13-plugins.js` is **batch c's** (in the tip, exports 0) — this branch carries no copy.
No new CSS and no glyphs: `.quick-menu`, `.qm-row`, `.qm-row .flag`, `.behind`,
`.stage`, `.stage img` are in `mock.css`.

---

## 2. Export numbers on `26cfc72` (`node scripts/export.mjs <frames>`)

| Frame | differing pixels | max delta | box |
| --- | --- | --- | --- |
| `15-quick-menu` | **0** of 2,073,600 | 0 | — |
| `15-quick-menu-confirm` | **0** of 2,073,600 | 0 | — |
| `09-plugin-on` | **0** of 2,073,600 | 0 | — |
| `10-plugin-off` | **0** of 2,073,600 | 0 | — |
| `05-playback` | 102,434 | 231 | x 0..1919, y 1026..1079 |
| `07-add-folder-empty` | 16,959 | 173 | x 88..892, y 201..300 |

- **Both quick-menu frames 0**, with the panel, the dimmed behind layer, the focused row's
  brackets + outside-right `Focus` pill and the confirm panel.
- **09-plugin-on 0** — the writer's `RowsView` `screen.widgets` + `WidgetStrip` landed in
  the tip, so the plugin tab, the widget strip (spec tag inside `.widget-body`, title at
  28 px on the dense screen) and the three rows all match now.
- **10-plugin-off 0** — `focus: { id, flag }` as shipped in `Card.jsx`.
- **05-playback — stop-and-report: the port matches the frame, the reference PNG is stale.**
  `StageView` vs a Chrome render of today's `05-playback.html`: **0 differing pixels**.
  That HTML vs `05-playback.png`: **102,434 px, box y 1026..1079** — the 54 px caption
  strip only; the frame body is identical. `05-playback.png` was last written at
  `e3db3fb` (2027-01-01), when `.caption` still had the translucent `var(--panel)`
  background (reference bg ≈ rgb(16,19,18)) instead of today's opaque `var(--bg)`
  (rgb(11,12,12)), and before the caption type settled; 32 of 59 PNGs predate the
  `c65c88a` refresh (27 refreshed). Matching it would mean changing a design value,
  so it needs a reference re-render (or a ruling that the current HTML render is the
  reference).
- **07-add-folder-empty — 16,959 px (x 88..892, y 201..300): a shared-file gap, not mine.**
  The fixture is rewritten to the tip's `settings` shape (`page: { kicker, title }`,
  `hint` string, no items), but `SettingsView.jsx` on the tip renders `PageHead`, `items`
  and `Hint` only — there is no `.empty-line` slot (I grepped the tip: no `EmptyLine`
  component and no `emptyLine` reader; `07-add-folder-empty` is the only frame in the set
  that draws `.empty-line`). The diff is the missing `No folders to add yet.` line plus
  the hint sitting where that line belongs. Settings view is batch c's file — request
  below.

---

## 3. Open items

### O1 — (resolved) view registration
The tip's `views/index.js` glob maps `QuickMenuView` → `quickMenu` and `StageView` →
`stage`, so the two fixtures resolve with no shared edit.

### O2 — (settled) focus shape
API.md §8/A1 text says `focus: true` + sibling `flag`; `Card.jsx` on the tip reads
`focus: { id, flag }`, `settings/focus.js` reads both, and batch c's `13-plugins` uses
`focus: true, flag` on the switch. This batch's fixtures use the object form everywhere
(09/10 cards, 15/15-confirm panel rows) and 09/10 export 0 with it.

### O3 — `07-add-folder-empty` needs an `.empty-line` slot in `SettingsView` (batch c)
Ask: render `screen.emptyLine` between `items` and `hint` (mock.css `.empty-line` already
exists: 30 px Instrument Sans 500, `margin-top: 34px`, `max-width: 1080px`), or tell me
to add it to my own view. Fixture is ready: `emptyLine: 'No folders to add yet.'`, no
`items`, no focus.

### O4 — `05-playback.png` reference refresh (design line)
Needs a re-render of the stale PNG (or the ruling above); the port is identical to the
frame HTML.

### O5 — `Behind` is rows-only
`components/quickMenu/Behind.jsx` draws the home layer (top bar + rows) the two
quick-menu frames sit on. A behind layer that is not rows (API.md §8/A3: `settings` on
72, `files` on 92) is `underDialog`'s (batch b). Flagged, not decided here.

---

## 4. Verification done

- `npm run build` passes on the rebased tree with all six fixtures and the two new views.
- Fixture strings checked against their frame HTMLs: all caption / heading / row / card /
label / hint strings literal; the only non-literal is the clock `21:15` (HTML splits it
with `.dcolon`).
- Behind rows compared with the HTML for 15 and 15-confirm: 2/2 rows each (titles, meta,
card order, art paths, progress), no focus in the layer.
- Numbers as in §2 (`app/out/`, the reference PNGs untouched, no shared file edited).
