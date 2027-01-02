# Batch b — `underDialog` (frames 06, 52, 61, 72, 81, 92)

Owner per API.md §9. Branch `design/mocks-react/b`, rebased onto
`origin/design/screens-2` @ `26cfc72`.

## 1. Numbers on `26cfc72`

```
node scripts/export.mjs 06-unsupported 52-live-error 61-retro-blocked \
    72-android-tv-failed 81-input-failed 92-cannot-preview 05-return
06-unsupported        differing pixels 0 of 2073600, max channel delta 0
52-live-error         0
61-retro-blocked      0
72-android-tv-failed  0
81-input-failed       0
92-cannot-preview     0
05-return             0        (rows, unchanged)
7 of 7 frames identical to their reference PNG
```

## 2. The family's files

- `src/views/UnderDialogView.jsx` — registers as `underDialog` by file name
  (`views/index.js` globs), so no shared file carries it.
- `src/components/underDialog/DialogPanel.jsx` — the dialog: `variant: 'cover' |
  'plain'`, `cover`, `icon: 'error'`, `title`, `body`, `action { label, focus }`.
  `components/Dialog.jsx` stays the shared, read-only one.
- `src/components/underDialog/Behind.jsx` — the dimmed `.behind` layer. Dim comes
  from mock.css `.behind` (`filter: brightness(.42)`), never a scrim; the layer
  draws no focus of its own.
- `src/components/underDialog/icons.jsx` — the `hdmi-port` glyph (see §4).
- `src/components/underDialog/underDialog.css` — the one page-behind offset.
- Fixtures: `06-unsupported`, `52-live-error`, `61-retro-blocked`,
  `72-android-tv-failed`, `81-input-failed`, `92-cannot-preview`.

## 3. The rebase: what was taken from the integration tip and why

Four of my six fixtures (`52`, `61`, `81`, `92`) already existed on the tip,
written for this view, and they were the better side of the conflict: same frame
data, in the vocabulary the landed components actually read (`icon: 'live-tv'`,
`icon: 'hdmi-port'`, `behind.view: 'files'` + the files payload, `go: '›'`).
Those four were resolved **to the tip's version**; my duplicates were dropped.
`06-unsupported` and `72-android-tv-failed` had no counterpart and are mine.

On top of the rebase, three things changed to match what landed:

1. **`Behind` now delegates instead of copying.** `behind.view === 'files'` renders
   `components/files/FilesBody.jsx` (its own header says underDialog renders it
   for 92); `behind.view === 'settings'` renders `components/settings/PageHead.jsx`
   + `SetRow.jsx`, which is what 70's Devices page draws. The page-behind
   renderers I had written in my family are gone.
   `72`'s fixture therefore speaks the settings family's prop names
   (`page.kicker`, `row.variant: 'dev-row'`, `row.go: 'Connect'`).
2. **The caps offset is a rule, not a number in a fixture.** `.behind` pads 148 px
   where `.screen.bare` pads 88 px, so a page behind its dialog needs the caps
   pushed down 60 px. `files.css` already carries that for 92; mine mirrors it for
   the settings body as `.behind .behind-settings .caps { padding-top: 60px }`,
   scoped to my wrapper so the two cannot double up.
3. **Dialog action focus is A1's object everywhere.** `52` and `61` still had
   `focus: true` + a sibling `flag`, and `81`/`92` used the id `dialog/back`.
   All six now read `focus: { id, flag }` with the element-scoped ids
   `dialog:back` / `dialog:try-again` (A1's own form is `switch:…`, `key:5`).
   `DialogPanel` reads exactly that and nothing else.

## 4. Two things to pass on

- **`hdmi-port` is a new glyph, and it lives in my family.** `81` was failing on
  the input cards' art (2390 px, the glyph ink of the three cards) because
  `icons.jsx` had no `hdmi-port`: `icon()` warns and draws nothing. Since
  `components/icons.jsx` merges every `components/<family>/icons.jsx` `ICONS` map,
  I added it in `components/underDialog/icons.jsx` — `class="ico"`, stroke 1.7,
  round caps, exactly the frames' inline SVG. Anyone drawing an input card
  (80-input-row) gets it from there; say the word if you would rather it sat in
  another family's file.
- **`92`'s fixture has no `dimmed: true` while `52`, `61` and `81` do.** Nothing
  breaks — the dim is `.behind`'s own CSS, so the flag is informational — but the
  four launcher-layer fixtures on the tip disagree. I left the tip's wording
  alone rather than churn a file another family wrote; if you want one rule, say
  which and I will make it consistent.

## 5. Verified

The export sweep above, on the rebased tree, with no temporary edits:
`views/index.js`, `components/icons.jsx` and every other shared file are
untouched (`git diff --stat origin/design/screens-2` is my family's files and my
fixtures only).

No colour, font size or radius anywhere in the fixtures, the view or the
components — the deferred B-E switches all stay tokens.
