# Component demand — batch b

Frames: `05-playback`, `06-unsupported`, `15-quick-menu`, `05-return`.
Branch: `design/mocks-react/b`, rebased onto `origin/design/screens-2` @ `40d6fd9`.
Phase A fixtures live in `docs/product/mocks/app/src/fixtures/<frame>.js` (the per-batch
folder is gone). Phase B is still gated — nothing below is ported beyond what the
frozen layer already draws.

## 1. Where the four frames stand on the stage-0 layer

| Frame | Fixture | `view` | Exports today? |
| --- | --- | --- | --- |
| `05-return` | `src/fixtures/05-return.js` | `rows` | **yes — 0 differing pixels of 2073600, max channel delta 0, PNG byte-identical** |
| `05-playback` | `src/fixtures/05-playback.js` | `stage` (not in `views/index.js`) | no — renders the "names view" message |
| `06-unsupported` | `src/fixtures/06-unsupported.js` | `dialog` (not in `views/index.js`) | no — same |
| `15-quick-menu` | `src/fixtures/15-quick-menu.js` | `quickMenu` (not in `views/index.js`) | no — same |

`05-return` reproducing byte for byte is also my stale-baseline answer: on `40d6fd9`
the row heads come out Instrument Sans sentence-case 28 px, the `.meta` counts 20 px
`--ink-2`, the focused card's large brackets hug the tile with the `Focus` pill inside
it at 10/10, and the three progress bars draw in `--accent` — all from the existing
`Row`/`Card`/`FocusRing`/`ProgressBar` and `mock.css`. No shared file was touched to
get there.

That means one of my four frames needs nothing from the freeze except the fixture
convention itself.

## 2. What the nine already cover (verified, not assumed)

`TopBar` (34 px Doto wordmark, Search/Settings chips, `Online`, `21:15` with the dot
colon), `RowHead`, `Row`, `Card` (art 300×156, title, optional `progress`, `focus` +
`flag` in the tile), `ProgressBar`, `FocusRing` (large and small), `Poster` (`cover`),
`Dialog` + `ErrorIcon` (the red circled `!`), and `assets.js` resolving
`artwork/…`, `wallpapers/…` and `assets/logo_avatar.png`.

My Phase-A questions about the asset root and about fonts are both answered by
`05-return`: the path tails `artwork/…` / `wallpapers/…` load, and the documented
`--virtual-time-budget=4000` render command gets the fonts in time. Both asks are
dropped.

## 3. What is still missing — five things

### 3.1 `view: 'stage'` — the player (`05-playback`)
A frame that is one artwork and no chrome: no top bar, no rows, no controls (the PRD
defines none), nothing focusable. The HTML is `<div class="screen"><div class="stage"><img>`
and mock.css already has `.stage` / `.stage img` (`inset: 0`, `object-fit: cover`).
Needs a view (and whichever component draws that image — `Screen` has no media child
today). The media must stay **under** the caption strip: `.stage` is `inset: 0` inside
the 1080 px `.screen`, and `.caption` is `z-index 30` with an opaque `--bg`, so the
bottom 54 px of the artwork are covered, not reserved.

And it must **not** pick up the v0.2 control bar — `33-player` is a different frame.
This one stays bare (no scrub bar, no title, no pills).

### 3.2 `view: 'dialog'` + the dimmed launcher (`06-unsupported`)
`Dialog.jsx` already draws `.dialog.t-panel` over "the dimmed launcher", but nothing in
the layer draws that launcher: the HTML is
`<div class="screen"><div class="behind">…</div><div class="dialog t-panel">…</div></div>`
— `.behind` is a child of `.screen` and the panel is its sibling.

What I need is the `behind` wrapper: `mock.css` `.behind` (`position: absolute; inset: 0;
padding: 148px 88px 0`, the same veil + wallpaper as `.screen`, and
`filter: brightness(0.42)`), with a top bar and rows inside it.

**It has to stay a filter on the launcher, not a scrim.** The panel's
`backdrop-filter: blur(20px)` samples what is painted behind it: with the dim as a
`filter` on `.behind` it samples dimmed pixels; with a scrim div or a wrapper
`opacity` it samples the undimmed launcher (and a scrim would darken the panel too).
Either mistake costs the whole frame, so this is the one place I would not
re-implement the primitive.

Also: `.behind`'s padding is `148px 88px 0` where `.screen`'s is `148px 88px 60px`. The
bottom value does not move my rows (they are top-anchored), but the two must not be
collapsed into one rule.

While the dialog is up the launcher's own focus is suspended: no card in `behind`
carries `focus`, and the frame has exactly one focus — the `Back` action.

### 3.3 `QuickMenu` + `view: 'quickMenu'` (`15-quick-menu`)
Nothing in the nine draws this panel. It is not a `Dialog`: different geometry,
different row shape, its own focus. mock.css already carries `.quick-menu`,
`.quick-menu .caps`, `.qm-row`, `.qm-row + .qm-row`, `.qm-row.focus` and
`.qm-row .flag` inside `.t-panel`, so the component only has to produce the markup:

- an `<aside>` panel (`.t-panel.quick-menu`): **460 px wide, `right: 88px`, vertically
  centred, padding 26/24/24**;
- a heading in `caps` (20 px, `--ink-3`, `padding: 0 10px 16px`);
- four rows, each 78 px with `0 22px` padding and 6 px between them, title font 26 px
  `--ink-2`;
- the focused row takes `--ink` + `background: var(--quiet-hover)` (a quiet-hover
  button, **not** an accent fill), the **small** brackets, and the pill to its right.
- **the panel must not clip its flag.** The focused row's pill starts at
  `row right + 18px` = 1826 — 6 px inside the panel's right edge (1832) — and ends past
  it over the frame's 88 px margin. `overflow` on the panel has to stay visible.

`confirm` is the only behaviour this still carries and does not draw: `Restart` and
`Power off` ask a second time (`15-quick-menu-confirm`, another batch). It is plain
data, no styling — say the word if fixtures should carry drawn content only and I
will drop it.

### 3.4 One focus per frame, and where the pill sits
My four frames never draw two focus rings. The three pill placements are all different
and all owned by the component that draws the element: inside the card's tile at 10/10
(`Card`, already right), outside right of the dialog action at +22 px (`Dialog`, already
right), and outside right of a quick-menu row at +18 px (new `QuickMenu`). `FocusRing`
itself stays ring-only — that is what stage 0 does and it should stay that way.

### 3.5 Nothing else
`Poster`/`ListItem`/`Keypad` are not used by my four frames beyond `Poster`'s `cover`
variant inside the dialog. No prop change is asked of any existing component.

## 4. The data I had to shape for the views that do not exist yet

Three fixtures name views that `src/views/index.js` does not have. I used the frames'
own class vocabulary so the mapping stays obvious; **rename them freely** — they are
data and I adapt at the freeze:

- `05-playback`: `view: 'stage'`, `screen: { stage: 'artwork/the-last-of-us.jpg' }`
- `06-unsupported`: `view: 'dialog'`, `screen: { behind: { topBar, rows }, dialog: {
  poster, title, message, action } }` — `Dialog`'s props as they are today, `error`
  left to its default (true) and `action.kind` left to its default (`btn-primary`).
- `15-quick-menu`: `view: 'quickMenu'`, `screen: { behind: { topBar, rows }, quickMenu:
  { heading, rows: [{ label, focus?, flag?, confirm? }] } }`

`behind` is the same `{ topBar, rows }` pair `rows` already takes, so the rows inside a
dimmed launcher are the same `Row` components — no second row format.

## 5. Accepted defects (point 4 of your message)

My four frames touch exactly one known-wrong item: the **progress bars draw in
`--accent`** (`05-return`, and the `behind` layers of `06-unsupported` and
`15-quick-menu`). That is `mock.css` `.prog i`, a CSS token — **no fixture literal and
no prop**, so when the `--ink` switch lands it reaches my frames with no fixture edit.

None of the other deferred items appear in my frames: no `.screen.dense` and no type
floor, no framed list rows, no `--ink-3` / `--panel` / `.switch.on` switch, no keypad,
no lock screen. Nothing of mine needs a colour, font size or radius anywhere in fixture
data.

## 6. What I checked

- **The gate on `05-return`**: `npm run export -- --frame 05-return` → differing pixels
  **0** of 2073600, max channel delta **0**, "wrote 05-return.png (byte-identical to the
  frame PNG)". No binary churn in the tree.
- `npm run export -- --frame 05-playback` → fails cleanly (the app renders the "names
  view" message), reference PNG left alone. That also proves all four fixtures import
  and the registry globs them without throwing.
- A script over the four `.html` frames vs the four fixtures, **75 assertions, all pass**
  in the new shape: caption `tag`/`num`/`name`/`note` and `<title>` byte-for-byte, the
  ordered image sequence (logo, cards, dialog cover), top-bar wordmark and clock, row
  titles and counts, card titles, progress values and how many cards carry a bar, which
  card / row is focused, the dialog title/message/action/flag, the quick-menu heading
  and row labels.

Not verified: `06-unsupported` and `15-quick-menu` cannot be exported until the two
views and the `QuickMenu` + `behind` pieces exist, so their pixel numbers are unmeasured
rather than known-good. When the freeze lands I port those three, run the export for
each, and report every number — anything I cannot reproduce without changing a design
value I will stop and report instead of adjusting.

## 7. One small thing about the export command

`npm run export` rewrites the reference PNG whenever the diff is 0, and reports whether
the bytes matched. For `05-return` it was byte-identical, so nothing moved. If one of my
other frames ever comes out "same pixels, different bytes" I will restore the reference
PNG from git and report both the pixel and the byte result rather than commit a new
binary — say if you want it kept instead.
