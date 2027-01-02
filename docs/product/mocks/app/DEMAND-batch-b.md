# Batch b — `underDialog` (frames 06, 52, 61, 72, 81, 92)

Owner per API.md §9. Branch `design/mocks-react/b`, based on `origin/design/screens-2` @ `d8f40cf`.

## 1. What this branch adds (my family's files only)

- `src/views/UnderDialogView.jsx` — the view: `Frame` → `Screen` → `Behind` + `DialogPanel`.
- `src/components/underDialog/DialogPanel.jsx` — the dialog `components/Dialog.jsx` is shared/read-only,
  so the family owns this one: `variant: 'cover' | 'plain'`, `cover`, `icon: 'error'`, `title`, `body`,
  `action { label, focus: { id, flag } }`.
- `src/components/underDialog/Behind.jsx` — the dimmed `.behind` layer: top bar + rows, or the page
  behind (72/92).
- `src/components/underDialog/icons.jsx` — the three glyphs the page behinds need (`tv`, `folder`, `file`),
  copied from the frames' own SVG. `ErrorIcon` is imported from the shared `components/icons.jsx`.
- Fixtures: `06-unsupported`, `52-live-error`, `61-retro-blocked`, `72-android-tv-failed`,
  `81-input-failed`, `92-cannot-preview`.
- `05-return` is untouched here and still exports at 0 differing pixels.
- `05-playback.js` and `15-quick-menu.js` are **removed** from this branch: §9 gives `stage` and
  `quickMenu` (frames 05-playback, 15, 15-confirm) to batch d. The data I had verified for them is in this
  branch's commit `bfcd571` if batch d wants to lift it.

## 2. Registration — the one thing that blocks the numbers

`views/index.js` is still static on `d8f40cf`, so all six fixtures render the "names view" message.
Please register:

```js
import { UnderDialogView } from './UnderDialogView.jsx';
// VIEWS
  underDialog: UnderDialogView,
```

The numbers in §3 were measured with **exactly that edit made locally and reverted before committing**
(`git diff -- src/views/index.js` on this branch is 0 lines). Nothing else in a shared file was touched.

## 3. Numbers on `d8f40cf`

| Frame | differing pixels | state |
| --- | --- | --- |
| `06-unsupported` | **0** of 2073600, max delta 0 | ✅ |
| `61-retro-blocked` | **0** | ✅ |
| `72-android-tv-failed` | **0** | ✅ |
| `92-cannot-preview` | **0** | ✅ |
| `05-return` | **0** | ✅ (rows, unchanged) |
| `52-live-error` | 1983106, box x 0..1919 y 0..1065 | blocked — Card icon-art (§4) |
| `81-input-failed` | 1983853, same box | blocked — Card icon-art (§4) |

## 4. The two blocked frames — and a crash worth fixing first

52 (live channel cards) and 81 (input cards) have **no art image**: the art box carries the hub's channel
`number` plus a TV glyph, or a port glyph. The shared `Card` renders `<img src={asset(art)}>`, and
`asset(undefined)` throws (`Unknown asset 'undefined'`), so those two frames render **blank** — 96 % of
pixels differ, not a styling gap. That is the `Card` icon-art item §9 assigns to the writer
("`icon`, `number`, `sub`, no `art`"), and it is shared with batch l (live cards) and batch n
(input / folder cards), so it is worth doing once.

My fixtures already speak in Card's words, so no fixture edit is needed when it lands:

- 52: `{ variant: 'lv', icon: 'tv', number: 1, title, sub, progress }` (the frame's `.lv-art` /
  `.lv-num` / `.lv-ico` / `.prog`)
- 81: `{ icon: 'port', title }` and `{ icon: 'port', title, inert: true, state: 'Can’t switch' }`

Glyph ids I need from `icons.jsx`: `tv` (live) and `port` (input) — exact path data and per-glyph caps in
`52-live-error.html` / `81-input-failed.html`. Until then a one-line guard (`art ? <img/> : null`) at least
stops the two frames from crashing, which would let me report a real diff box instead of a blank page.

## 5. The page behind (72, 92) — contract note

A3 says those two behinds name their view (`settings`, `files`). No view resolver is shared yet, and
importing `views/index.js` from a view would be a cycle, so `Behind.jsx` draws both pages from the fixture's
layer data: `page { caps, title }` plus `rows` (`{ kind: 'device', icon, label, sub, action }` for 72;
`{ kind: 'folder' | 'file', label, action | state, inert }` for 92). 72 and 92 are my frames, so nothing
another family owns was duplicated.

If you would rather have delegation, the contract I would suggest: `screen.behind: { view: 'settings' |
'files', ...that view's own payload }` resolved by a helper exported from a **non-globbed** module
(e.g. `src/views/resolve.js`) that both `App.jsx` and `UnderDialogView.jsx` can import. The resolver is a
shared-file change, so I have not made it — say the word and I switch 72/92 in one edit.

One number I could not put in a token: the two page frames carry `padding-top: 60px` on their caps strip as
an inline style. It sits in `Behind.jsx` with a comment until `src/css/*.css` is globbed and a family sheet
can hold it.

## 6. Focus and dim, as implemented

- One focus per frame: the dialog's action, `focus: { id, flag }` (A1) — ids `dialog:back` and
  `dialog:try-again`. The layer behind draws no focus, and the "no standalone flag" rule holds across all
  six fixtures.
- The dim is mock.css `.behind`'s `filter: brightness(.42)`; a fixture only writes `dimmed: true` (A2).
  I deliberately do **not** pass `Screen`'s `dim` prop — that would dim the dialog panel too.
- `variant` on a retro card takes the frame's own classes as one string (`'retro no-core'`), because
  `v02.css` needs both. If Card would rather take a list, it is one edit in the fixture.

## 7. What I verified, and what I did not

Verified: 150 assertions over the six `.html` frames vs the six fixtures — captions and `<title>`
byte-for-byte, the `sheets` list, the ordered image sequence (logo, cards, dialog cover), behind row
titles/metas, card titles/subs/progress/states/numbers, the two page behinds' caps/title/labels/states/subs,
and the dialog's variant/icon/title/body/action/flag, plus "no card in the layer carries focus".
The export numbers in §3.

Not verified: 52 and 81 (blocked on Card icon-art, §4); and every number in §3 assumes the §2 registration
lands unchanged.
