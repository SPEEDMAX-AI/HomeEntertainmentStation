# Batch n - files + switched views, and the 80/81/90/92 fixtures

Branch `design/mocks-react/n` on `origin/design/screens-2` @ `3c865fa` (pass 1,
registration by file, the shared-file backlog and the live ProgressBar kind).
Owner of `files` (91) and `switched` (82); fixtures for 80, 81, 82, 90, 91, 92.

## 1. New files this branch owns (nothing else touched)

| file | what |
| --- | --- |
| `src/views/FilesView.jsx` | view `files`: `Frame` + bare `Screen` + `FilesBody` (91) |
| `src/views/SwitchedView.jsx` | view `switched`: `Frame` + `Screen variant="bare in-switched"` + `Switched` (82) |
| `src/components/files/FilesBody.jsx` | the folder page body: caps, `PageTitle`, `.fl-list`, `Hint`; reused by 92's behind |
| `src/components/files/FileListRow.jsx` | the `.fl-row` row (glyph, label, `go` or `state`, focus ring / weak ring) |
| `src/components/files/Switched.jsx` | the `.sw-box` block (port glyph, title, back line) |
| `src/components/files/icons.jsx` | the family glyphs `hdmi-port` (1.7 / 1.4 prop), `folder`, `file` + `FILE_ICONS` / `fileIcon(name)` |
| `src/components/files/files.css` | two rules: `.files-body .fl-row` reads `--row-*` (item C), `.behind .files-body .caps` offsets 92's behind |

No existing shared file was edited. `views/index.js` globs `./*.jsx`, so
`FilesView.jsx` registers as `files` and `SwitchedView.jsx` as `switched` with no
shared edit. `FilesBody` imports the shared `PageTitle` and `Hint` (read-only) and
its own `files.css` from JS, so no `main.jsx` / `families.css.js` entry is needed.
Everything else a `.fl-row` or the switched block looks like is already in
`v02.css` (linked by the fixtures' `sheets: ['v02']`). The family icons module
exports `FILE_ICONS`, **not** `ICONS`, on purpose: the shared glyphs in
`components/icons.jsx` bake their host class (`row-ico` at 1.8 for the settings
rows), while the files glyphs need `row-ico` at 1.7, `sw-ico` at 1.4 and (for
80/90) `ico` - one shared name cannot carry three classes.

## 2. Acceptance numbers (Chrome headless 1920x1080, frames' own render command)

Clean tree, no temporary edits (`views/index.js` registers the two views by file):

`node scripts/export.mjs 82-input-switched 91-files-browser`:

```
82-input-switched  differing pixels 0 of 2073600, max channel delta 0
91-files-browser  differing pixels 0 of 2073600, max channel delta 0
2 of 2 frames identical to their reference PNG
```

Regression: `node scripts/export.mjs 01-home` -> `differing pixels 0 of 2073600,
max channel delta 0` (the family css in the bundle does not touch shared frames).

## 3. Still pending (not mine, in dependency order)

- **writer, `Card` icon-art for 80/90** (shared `Card.jsx`): `artClass` at `3c865fa`
  maps `icon === 'live-tv'` to `lv-art` and every other `icon` to `sh-art`, and the
  shared `ICONS` map has no `hdmi-port` / `folder` at 1.7. 80/90's input and folder
  cards are the frames' `.art.in-art` tile (1 px `--border`) with `<svg class="ico">`
  at 62 px (v02.css `.in-art .ico`). Ask: map `icon: 'hdmi-port' | 'folder'` (or an
  `in-art` variant) to `in-art`, and let the `ico` class be the glyph's - the paths
  are in `components/files/icons.jsx` (`HdmiPortIcon`, `FolderIcon`). 80/90 cannot
  export until this lands; their fixtures already carry `icon: 'hdmi-port' |
  'folder'` with no `art`.
- **batch b, `underDialog` (92) + `Dialog` `plain` (81, 92)**: `screen.behind` is
  `{ view: 'files', page: { caps, title }, rows }` (no hint, no focus/brackets/weak).
  Render `<div className="behind"><FilesBody {...behind} /></div>` inside the dimmed
  launcher layer; `.behind .files-body .caps { padding-top: 60px }` in
  `components/files/files.css` puts the page at 91's y-position, so b needs no
  number in the behind.
- **writer / b, dialog action focus (81, 92)**: the fixtures carry
  `action: { label: 'Back', focus: { id: 'dialog/back', flag: 'Focus' } }` per A1
  (the action is the focused element). `Dialog.jsx` at `3c865fa` reads `action.focus`
  as truthy but takes the pill text from `action.flag`, so the ring draws and the
  `Focus` pill does not until the writer aligns `Dialog` with A1 (or b maps it).
- **writer, item C cleanup**: `components/files/files.css` already frames `.fl-row`
  from `--row-surface` / `--row-border` / `--row-radius`; the literal rules stay in
  `v02.css` until the writer drops or tokenises them (same values today, no pixel
  moves either way).
- **`PageHead`**: not landed; `FilesBody` draws the caps line directly and uses the
  shared `PageTitle` for the h1. When the settings `PageHead` lands, swapping is a
  one-line change.

## 4. Fixture shapes (API.md A1 focus)

- focus is `{ id, flag }` on the focused element: 80 `inputs/playstation-5`,
  90 `files/usb-drive`, 91 `files/holiday-2024` (`Focus · OK opens`), 81/92
  `dialog/back`.
- 91: `view: 'files'`, `screen: { variant: 'bare', page: { caps, title }, rows, hint:
  { text, variant: 'fl-hint' } }`; rows `{ icon, label, go, focus, inert, state,
  brackets, weak }` - the inert row is `inert + brackets + weak` + `state`, no `go`.
- 82: `view: 'switched'`, `screen: { icon: 'hdmi-port', title, message }` (no class
  names; the view sets `bare in-switched`).
- 80/90: `view: 'rows'`, icon cards `{ icon, title, focus }`, inert card `{ icon,
  title, inert, brackets, weak, state }`; 80 has `hint: { text, variant: 'in-hint' }`,
  90 has none; 90's row carries `specTag`.
- 81/92: `view: 'underDialog'`, `screen.behind` as in section 3, `dialog: { variant:
  'plain', icon: 'error', title, body, action }`.
- No colour, font size or radius in any fixture or view.

## 5. Corpus details the port keeps

- 80/90: `Continue watching` has `meta` 5 with 4 cards drawn.
- 90 has no hint; 81's behind has no `specTag`; 92's behind has no hint; 81/92's
  behind carries no `focus`, `brackets`, `weak` at all.
- 91 is a **bare** screen - no top bar (API.md section 3's "top bar" for `files` was
  wrong; the `files` view draws no header).
- Apostrophes verbatim: `’` (U+2019) in the badges and dialog titles (`Can’t switch`,
  `Can’t preview`, `Can’t switch to Nintendo Switch`, `Can’t preview this file`),
  straight `'` in `device's`, `select_input's`, `TV's`. `·` (U+00B7) in pills and
  flags, `—` (U+2014) in caption notes and screen names, `›` (U+203A) in rows.

## 6. Not done

- 80/90 not exported: waiting on the writer's `Card` `in-art` mapping (section 3).
- 81/92 not exported: waiting on batch b's `underDialog` and the `Dialog` action
  focus alignment.
