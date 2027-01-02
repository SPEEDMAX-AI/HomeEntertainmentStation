# Batch f — fixtures, status, numbers

Frames: `14-apps`, `70-android-tv-found`, `71-android-tv-row`, `72-android-tv-failed`.
Branch `design/mocks-react/f`, rebased onto `origin/design/screens-2` @ `26cfc72`.

Batch f is **not** a view owner (API §9). Its job is the four fixtures plus re-exporting them as
the views and shared-file work land.

---

## 1. Fixtures on this branch

| frame | view | fixture | owner |
| --- | --- | --- | --- |
| `14-apps` | `settings` | **the tip's** (settings family, batch c) | landed |
| `70-android-tv-found` | `settings` | **the tip's** (settings family, batch c) | landed |
| `71-android-tv-row` | `rows` | this branch | verified 0 |
| `72-android-tv-failed` | `underDialog` | this branch | waits on batch b |

The rebase onto `26cfc72` conflicted on `14-apps.js` and `70-android-tv-found.js`: the settings
family had already ported both against the shipped `SettingsView` (`page: { kicker, title }`,
`variant: 'dev-row'`, `icon: 'tv'`, `hint` as a string or `{ text, variant }`). I took the tip's
versions — they are the ones the shipped view reads, their strings check verbatim against the two
frames, and both export 0. My versions of those two files are dropped.

`72-android-tv-failed.js` keeps `screen.behind` (its own `view: 'settings'`, `dimmed: true`) but
its inner settings data now uses the same shipped shape, so it can be handed straight to the
`underDialog` view when batch b lands it.

---

## 2. Export numbers on `26cfc72`

`node scripts/export.mjs 14-apps 70-android-tv-found 71-android-tv-row 72-android-tv-failed`:

| frame | differing pixels | max channel delta |
| --- | --- | --- |
| `14-apps` | 0 of 2073600 | 0 |
| `70-android-tv-found` | 0 of 2073600 | 0 |
| `71-android-tv-row` | 0 of 2073600 | 0 |
| `72-android-tv-failed` | 1984558 | 244 |

`01-home` also re-exported at 0 (the earlier non-zero reading did not reproduce — flake).

**72 is the one open frame**: `underDialog` is not on the tip (`src/views/` has `rows`,
`SettingsView`, `SearchView`, `LockView`, the media views, `VideosEmptyView`, `SwitchedView`), so
the render is the "names view 'underDialog'" line. It reaches 0 when batch b's view lands.

---

## 3. What 72 needs from `underDialog` (batch b)

- `screen.behind` + `screen.dialog` per API §8 A3; `dialog.variant: 'plain'` (no cover), the red
  circled `!` from `icon: 'error'`, `body`, and one `action { label: 'Try again', flag: 'Focus' }`.
- The behind layer is the **device settings page**, not home rows: 72, 92 (files) and 81 (rows) are
  the three shapes across that view's six frames.
- `.behind` starts at the page's 148 px top padding, so this frame's breadcrumb sits 60 px from
  the top (inline in the HTML frame) rather than the settings page's 88 — a view rule, not fixture
  data.
- Nothing in the layer is focused: behind a dialog there is no ring, no weak, no flag (API §2).

---

## 4. Fixture contract checks (API §1, §5)

- No colour, font size, radius, class name or geometry number in the fixtures on this branch.
  The only numbers are `meta` (5 / 4) and `progress` (percentages) — hub data, not geometry.
- Assets are path tails only (`artwork/…`, `wallpapers/…`), no `../../`.
- `71`: `meta: 5` over four cards stays (API §1: a snapshot stays a snapshot); `specTag` inline on
  row 2; `focus: { id: 'watch-next/harbour-live', flag: 'Focus' }` on the first card of that row.
- `sheets`: `['v02']` on 71 and 72 — the frames' own link order and nothing else.
- `clock: '21:15'` literal on 71's top bar.
- The `tv` glyph is no longer a request: it landed in `components/settings/icons.jsx` with the
  device rows.

---

## 5. Notes for the docs side

- `NOTES-android-tv.md` says 70's subtitle is `Found on this network`; the frame HTML and PNG say
  `Already known to this box`. Design line's to fix; the fixtures follow the frame.
- The export CLI reads positional frame ids (`process.argv.slice(2)`), not A6's `--frame <id>`.
