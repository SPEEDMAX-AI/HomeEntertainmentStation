# Component demand list — batch e

Frames ported by this batch: **`08-appearance`**, **`12-settings`**,
**`12a-settings-lock`**, **`70a-settings-devices`**. Four 1920×1080 frames,
acceptance = 0 differing pixels against each shipped `.png`.

Phase A (this commit) is fixtures + this list. No component code, nothing
outside `docs/product/mocks/**`.

## What batch e mounts from the frozen nine

| Component | Batch e use |
| --- | --- |
| `FocusRing` | Twice. `size="sm"` on the focused choice tile (08 Theme › Dark). `size="lg"` on the focused settings row (12 / 12a / 70a row 1). |
| `Card` | Once: the preview card inside 08's right column. Must carry the class `mini` on the card element itself — see R5. |
| `TopBar`, `RowHead`, `Poster`, `ListItem`, `Dialog`, `Keypad`, `ProgressBar` | Not used. None of my four frames draws a top bar, a row head, a poster, a list item, a dialog, a keypad or a progress bar. |

## Requests

### R1 — `PageHead`: the settings page header

All four frames open with a kicker and a page title and **no top bar**:
`.caps` + `h1.page-title`, both rules already in speed.css / mock.css.

Props: `kicker`, `title`.

- 08: kicker `Settings`, title `Appearance`.
- 12 / 12a / 70a: kicker `Menu › Settings`, title `Settings`.

Not batch-e-only: `page-title` appears in 21 frames of the set, and
`.screen.bare` (no top bar — `padding-top: 88px` instead of `148px`) in 21. So
the frame wrapper also needs a **no-top-bar screen variant** as a prop; the
padding difference is `mock.css .screen.bare` and it is not cosmetic.

### R2 — `SetRow`: the settings list row

Draws `.set-row` (mock.css), `.set-row .row-ico`, `.set-row .sub`,
`.set-row .go`.

Props batch e needs:

| prop | value in batch e | what it draws |
| --- | --- | --- |
| `icon` | `folder` / `sliders` / `plug` / `grid` / `tv` / `padlock` | the 30×30 `<svg class="row-ico">` — icon art is R6 |
| `label` | `Content sources`, `Appearance`, … | the row name |
| `sub` | optional; `Movie folders on this box`, `Off`, … | second line, shell's own string |
| `chevron` | `true` on every row of 12 / 12a / 70a | `<span class="go">›</span>`, `margin-left: auto` |
| `focus` | row 1 only | `FocusRing size="lg"` |
| `flag` | `Focus` (row 1 only) | the light pill, `.set-row .flag` puts it at the right, vertically centred |
| `tag` | `v0.2 · opens 70` (70a Devices), `v0.2 · opens 110` (12a Lock screen) | the `.spec-tag` review pill above the row's top-right — an annotation, not UI |

**One hard constraint:** the frames nest `.sub` *inside* the label's `div` —
`<div>Content sources<div class="sub">…</div></div>` — not as a sibling. Both
lines are one flex item of `.set-row`; made siblings they add a third flex
child and the row's icon gap and right-hand anchor move. Please keep the
nesting.

Cross-batch (not mine to decide, but `mock.css` already carries the classes, so
one freeze should cover them): a row with no icon at all (14-apps),
`.set-row.idle` (dim, 14), `.set-row.weak` (14), `.set-row.standalone` (40 px
top margin, 07), a `.switch-wrap` trailing control with its own small `bk`
brackets and flag (13, 110), a text trailing action `<span class="go">Connect</span>`
(72), and `.dev-row` (70, 72 — v02.css shrinks `.go` to 22 px and moves the
flag to `right: 210px`).

### R3 — `ChoiceGroup` + `ChoiceTile`: the swatch picker (08 only)

`08-appearance` is the only frame in the set that uses `.choice` /
`.choices` / `.group` / `.themeswatch` / `.glyphs` / `.preview` / `.layout`.
If you would rather these stay **local markup inside 08's own frame
component** than become shared components, say so — either is fine for me,
but the freeze has to name one, because it decides who writes them.

`ChoiceGroup`: `title` → `.group h3`; the tiles → `.choices`; `hint` →
`<p class="hint">` **inside** `.group`, after `.choices` (the frame puts it
there; `.group`'s `margin-top: 24px` and `.hint`'s `margin-top: 12px` both
count). Theme has no hint, Wallpaper and Icons do.

`ChoiceTile`: `.choice`, plus `.selected` and `.focus`; `FocusRing size="sm"`
when focused; `.flag` when flagged. The tile's preview comes from a
`swatch` discriminant:

| `swatch` | markup the frame draws | extra data |
| --- | --- | --- |
| `dark` | `.themeswatch.dark` with `<i>` then `<b>` | — |
| `light` | `.themeswatch.light` with `<i>` then `<b>` | — |
| `image` | `.swatch` with inline `background-image` | `image`: asset tail, e.g. `assets/wallpapers/wallpaper-mosaic.png` |
| `glyphs` | `.glyphs` holding the set's three `.ico` glyphs — R6 | `glyphs`: `set-a` / `set-b` |
| `own` | `.swatch.own` holding the `+` character | — |

`.choice-label` carries `<span class="accent-dot">` **only** on the selected
tile (`.choice .accent-dot { margin-right: 9px }`). `detail` draws the
`<small>` line (`Default`, `Default (v0.2)`).

### R4 — `Button`

08 has one: `Restore defaults`, `.btn.btn-secondary.restore`. `.btn` /
`.btn-secondary` are speed.css, `.restore` is mock.css (`height: 62px`,
`padding: 0 26px`, `margin-top: 26px`, inline-flex, centred) and the
`.hit, .remove, .restore { … font-size: 22px; font-weight: 500 }` rule sets its
type. Not focused, no flag, no brackets.

Props needed: `label`, `variant` (`secondary`), `role` (`restore`).

Cross-batch: `.hit` (06, 61, 72, 81, 92), `.remove` (07), `focus` +
`FocusRing size="sm"`, and the outside-right `flag` the `.remove .flag,
.restore .flag` rule positions.

### R5 — `PreviewPanel` and 08's two-column shell

08's body is `.layout` (`grid-template-columns: 1fr 470px; gap: 30px`) with
`.settings-panel.t-panel` on the left and `.preview` on the right. Only 08 uses
`.layout`; the other settings pages are one column.

The right column is `.preview` > `.preview-veil.t-panel` > `.caps` `Preview` +
a `Card`. The card needs the class `mini` on the card element — `.mini` sets
`width: 240px`, and `.mini .art { height: 134px }` / `.mini .title { font-size:
23px }` are descendant rules of `.card.mini`. The `Card` as frozen already
takes a `variant` prop that is appended to the class list, so `variant="mini"`
would do it — please confirm that is the sanctioned way rather than a new prop.

**Do not "fix" one thing here:** `.preview`'s `background-image` is
`var(--frame-wallpaper)` — the crop sheet mock.css closes over in `:root` —
not the wallpaper the page has selected. That is what the shipped PNG shows and
the pixels depend on it.

### R6 — the glyphs (12 SVGs)

The nine components do not cover these, and `icons.jsx` currently carries only
`SearchIcon`, `SettingsIcon` and `ErrorIcon`. Batch e needs six settings-row
icons and six icon-set glyphs, drawn verbatim from the frames. Its own header
comment invites additive glyphs, but `icons.jsx` is a shared file: please either
add these twelve there, or hand batch e a frame-local icon module to own.

Row icons (`.row-ico`: viewBox `0 0 24 24`, `fill="none"`,
`stroke="currentColor"`, `stroke-width="1.8"`). **`stroke-linecap` /
`stroke-linejoin` differ per icon and the pixels depend on it:**

| id | frames | line attrs | shapes |
| --- | --- | --- | --- |
| `folder` | Content sources | round / round | `<path d="M3 7h7l2 3h9v9H3z"/>` |
| `sliders` | Appearance | round only | `<path d="M4 7h16M4 12h16M4 17h16"/>` + `<circle r="2.2" fill="currentColor" stroke="none">` at `(9,7) (15,12) (7,17)` |
| `plug` | Plugins | round / round | `<path d="M9 3v6M15 3v6M6 9h12v3a6 6 0 0 1-12 0zM12 18v3"/>` |
| `grid` | Apps | **neither** | four `<rect rx="1" width="7" height="7">` at `(3,3) (14,3) (3,14) (14,14)` |
| `tv` | Devices | round / round | `<rect x="2.5" y="5" width="19" height="12.5" rx="2"/><path d="M8.5 20.5h7M12 17.5v3"/>` |
| `padlock` | Lock screen | round / round | `<rect x="4.5" y="10.5" width="15" height="9.5" rx="2"/><path d="M8 10.5V8a4 4 0 0 1 8 0v2.5"/>` |

Icon-set glyphs. `.ico` is 24×24 with `fill: none; stroke: currentColor;
stroke-width: 1.8; linecap/linejoin round` set by **mock.css**, and
`.glyphs .ico` is 28×28. Set A draws outline, set B draws `.ico.solid`.

| set | # | shapes |
| --- | --- | --- |
| A | 1 | `<path d="M3 7h7l2 3h9v10H3z"/>` |
| A | 2 | `<path d="M4 6h16v3H4zM4 11h16v3H4zM4 16h10v3H4z"/>` |
| A | 3 | `<path d="M4 7h16M4 12h16M4 17h16"/>` + three `<circle r="2.2" fill="currentColor" stroke="none">` at `(9,7) (15,12) (7,17)` |
| B | 1 | `<path d="M3 7h7l2 3h9v10H3z"/>` |
| B | 2 | `<path d="M7 5h14v8H7zM3 9h4v8H3z"/>` |
| B | 3 | `<path d="M3 8h18v2H3zM3 16h18v2H3z"/>` + `<circle r="2.4">` at `(15,9) (9,17)` |

Set A #3 and set B #3 carry their dots as inline-filled circles; set B's dots
take their fill from `.ico.solid`, so the circles must not hard-code
`fill="currentColor"` there or set B draws the same dots twice over.

## Deviations from the frozen sheets

**None.** Every rule my four frames need already exists in speed.css /
mock.css / v02.css: `.screen.bare`, `.caps`, `.page-title`, `.set-row` (and
its `.row-ico` / `.sub` / `.go` / `.flag` children), `.spec-tag`, `.hint`,
`.group`, `.choices`, `.choice` (+ `.selected`, `.choice-label`, `small`,
`.accent-dot`), `.themeswatch`, `.swatch`, `.glyphs`, `.ico`, `.preview`,
`.preview-veil`, `.mini`, `.layout`, `.settings-panel`, `.t-panel`, `.restore`,
`.btn-secondary`, `.bk` / `.bk-lg`, `.flag`. No type, colour, spacing, size or
focus-bracket value has to change to match a shipped PNG.

## Fixtures written in Phase A

`app/src/frames/<frame>.js` — one data-only module per frame, `export const
frame = { … }`. Field names (provisional until the freeze publishes the real
format):

- `file`, `png`, `title`
- `caption`: `{ pill, num, screenName, note }` — verbatim; captions and
  numbering untouched
- `topBar`: `false` on all four
- `sheets`: the extra sheets the hand-written frame `<link>`s besides
  `mock.css` — `[]` for 08 and 12, `['v02']` for 12a and 70a
- `heading`: `{ kicker, title }` — R1
- `rows`: `[{ id, icon, label, sub, chevron, focus, flag, tag }]` — R2
- `groups`: `[{ id, title, choices: [{ id, swatch, image, glyphs, label,
  selected, detail, focus, flag }], hint }]` — R3
- `action`: `{ id, label, variant }` — R4
- `preview`: `{ kicker, card: { art, title } }` — R5

Asset paths keep the tail the frame markup uses, as `src/assets.js` already
expects: `assets/wallpapers/wallpaper-mosaic.png`,
`assets/wallpapers/wallpaper-crop.jpg`, `artwork/the-last-of-us.jpg`.

Every string in the four fixtures was checked against its `.html` frame with a
script — all verbatim, including `›`, `·`, `—` and the two hint sentences.
