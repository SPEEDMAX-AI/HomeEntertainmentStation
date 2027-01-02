# Batch c — `settings` family (API.md §9)

Frames: `07-movie-folders`, `07-movie-folders-empty`, `07-add-folder`, `12-settings`,
`12a-settings-lock`, `13-plugins`, `14-apps`, `70-android-tv-found`, `70a-settings-devices`,
`110-lock-settings`. Branch `design/mocks-react/c` on `origin/design/screens-2` @ `d8f40cf`.

## 1. Result

`node scripts/export.mjs <frame>` — **10 of 10 frames, differing pixels 0 of 2073600, max
channel delta 0**:

```
07-movie-folders        0      12-settings             0      14-apps                 0
07-movie-folders-empty  0      12a-settings-lock       0      70-android-tv-found     0
07-add-folder           0      13-plugins              0      70a-settings-devices    0
110-lock-settings       0
```

Measured with the view registered locally (one line in `src/views/index.js`) and that line
**reverted again before the commit** — the shared file is the writer's. Nothing else was needed:
the family ships no stylesheet of its own, because every class these pages draw (`caps`,
`page-title`, `group`, `set-row`, `folder`, `picker`, `switch-wrap`, `hint`, `spec-tag`, `flag`,
`row-ico`) is already in `mock.css` / `v02.css` / `speed.css`.

**Registration for the writer:** `src/views/SettingsView.jsx` -> view name `settings` (one line in
`src/views/index.js`, or the file-drop glob when that lands).

## 2. Files added (new files only — no shared file edited)

```
src/views/SettingsView.jsx              the view: PageHead + items (rows and groups) + hint
src/components/settings/PageHead.jsx     kicker (.caps) + title (.page-title)
src/components/settings/Hint.jsx         .hint, + the v02 `dev-hint` variant
src/components/settings/SetRow.jsx       .set-row / .dev-row: icon, label, sub, go, tag, focus, weak, idle, standalone, control, action
src/components/settings/SourceRow.jsx    .folder: label, sub, subError, focus, flag, action
src/components/settings/PickerRow.jsx    .picker: icon, label, focus, flag
src/components/settings/Switch.jsx       .switch-wrap + .switch(.on) — the control holds the focus
src/components/settings/Button.jsx       .btn.btn-secondary.remove
src/components/settings/icons.jsx        the family's row glyphs, by id
src/components/settings/focus.js         reads the pill text from either focus shape
src/fixtures/<10 frames>.js              the ten fixtures
```

Fixtures follow the frozen names: `page: { kicker, title }`, `items`, a group as
`{ kind: 'group', title, items, hint }` inside `items`, `control: { kind: 'switch', on, focus, flag }`,
`action: { label: 'Remove' }`, `icon: '<name>'`, `tag` for a row's spec-tag, `sheets` as the
frame's own link list (`[]`, `['v02']`, or `['v02', 'lock']` for 110).

## 3. Glyphs (API.md §8 A5, §9)

All eight live in `src/components/settings/icons.jsx`, copied from the frames' own SVG with their
per-glyph caps / joins, and drawn without `width`/`height` so `.row-ico` sizes them (26 px, 30 px
in a `.set-row`): `folder`, `folder-plus`, `appearance`, `plug`, `apps`, `tv`, `lock`, `key`.
Nothing to add to `icons.jsx` for this family.

## 4. Two things to know at integration

- **`13-plugins.js` exists on batch d's branch too**, written before §9 moved the frame to this
  family. Theirs uses the pre-§9 names (`breadcrumb` / `pageTitle`); mine uses the frozen
  `page: { kicker, title }` and exports at 0 diff. One of the two has to go — mine is the one that
  matches the frozen field names.
- **`15-quick-menu-confirm.js` is no longer on this branch.** §9 gives `quickMenu` + `stage` to
  batch d; my Phase-A copy of that fixture is still in commit `b34de49` if it is useful to them.

## 5. Focus shape — both accepted, one ruling still open

The design line's message for this pass says focus is `focus: true` + `flag`; API.md §8 A1 says
`focus: { id, flag }` with no standalone flag prop, and that is what pass-1 `Card.jsx`,
`01-home.js` and batch a's fixtures carry. The family's fixtures use `focus: true` + `flag` (the
message, and batch d's `13-plugins` which this view also renders), and `settings/focus.js` reads
either shape, so a settings fixture written either way draws the same pill. Worth one line in
§8 either way.

## 6. Rule 4

No colour, font size or radius in any of the ten fixtures or in the family's components — the
only inline style in the family is none at all. The deferred looks stay tokens: **B** the
progress bar is not in this family; **C** the `.folder` box is still `--row-surface` /
`--row-border` / `--row-radius` in `mock.css` and `SourceRow` only emits the class.

## 7. Checks run

- `node scripts/export.mjs` on all ten frames: 0 differing pixels each (above).
- A script over the ten fixtures: `documentTitle`, all four caption fields, every text node of the
  frame body (161 checks) and the `sheets` list against each frame's own `<link>` list — 0
  problems; plus a scan for colour / size literals — none.
- `01-home` still exports at 0 differing pixels on this tree (re-ran after `npm ci`).
