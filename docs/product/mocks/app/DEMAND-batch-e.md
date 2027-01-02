# Component demand list — batch e

Frames ported by this batch: **`08-appearance`**, **`12-settings`**,
**`12a-settings-lock`**, **`70a-settings-devices`**. Four 1920×1080 frames,
acceptance = 0 differing pixels against each shipped `.png`.

## Status against the freeze — `API.md` §8 on `eda0614`

Fixtures are on `eda0614` at `app/src/fixtures/<frame>.js`.

| ask | how the freeze settles it |
| --- | --- |
| R1 `PageHead` | granted — §4 lists `PageHead`, §8.A7 puts it in pass 2 |
| R2 `SetRow` | granted — `ListItem`'s `SetRow` shape, `sub` nested inside the label div, chevron, `tag`, `standalone`; `SpecTag` is the pill primitive |
| R3 `ChoiceGroup` / `ChoiceTile` | granted, with `preview` as the discriminant |
| R4 `Button` | granted for 08 in the design line's reply — the writer names the primitive (O2) |
| R5 preview panel | granted — it belongs to the `appearance` view (O2) |
| R6 the twelve glyphs | settled as a rule — §8.A5: each demand doc lists its glyph ids with exact path data, the writer lands them in `icons.jsx` per pass and exports the name → element map. The ask stands in full below. |
| R7 the two view names | granted — §8.A3: `settings` for 12 / 12a / 70a, `appearance` for 08 |

What §8 changed in the four fixtures:

- **A1** — `focus: true` with a sibling `flag` is the shape after all (the §2
  object form is withdrawn), so the three focused rows and 08's focused tile
  carry the boolean again.
- **A3** — the `settings` view reads `screen.items`, not `rows`; 08 gets its
  own `appearance` view.
- **A4** — `icon` is a name the view resolves through `icons.jsx`, and `hint`
  is `{ text, variant }`, so 08's two group hints are objects.

Still open: three field names §8 does not spell out — see **Open after §8** at
the end of this file.
## What batch e mounts from the nine

| Component | Batch e use |
| --- | --- |
| `FocusRing` | Twice. `size="sm"` on the focused choice tile (08 Theme › Dark). `size="lg"` on the focused settings row (12 / 12a / 70a row 1). |
| `Card` | Once: the preview card inside 08's right column. Must carry the class `mini` on the card element itself — see R5. |
| `ListItem` | Every row of 12 / 12a / 70a — see R2, which just needs one more prop. |
| `Screen` | All four: `variant: 'bare'`, `topBar: null`. Published and correct. |
| `Caption`, `Frame` | All four, as published. |
| `TopBar`, `RowHead`, `Poster`, `Dialog`, `Keypad`, `ProgressBar` | Not used. None of my four frames draws a top bar, a row head, a poster, a dialog, a keypad or a progress bar. |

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

### R2 — the settings list row: `ListItem` already covers it but for `tag`

`app/src/components/ListItem.jsx` is the settings row I asked for:
`variant: 'set-row'`, `label`, `sub`, `icon`, `go` (the chevron text),
`flag`, `focus`, `weak`, `idle`, `standalone` — and it nests `.sub` inside
the label's `div`, which was the hard constraint. Nothing to add for my four
frames except two things:

- **`tag`** — the `.spec-tag` review pill the frames hang *above* the row
  (`top: -30px; right: 0`). 70a Devices carries `v0.2 · opens 70`, 12a Lock
  screen `v0.2 · opens 110`. `ListItem` has no prop for it. 07 / 13 / 14 / 70
  / 72 / 110 use `.spec-tag` on a row head, a `.picker` and a `.tv-tab` as
  well, so it is worth having once.
- **`icon` is an element, not a name.** A fixture can only name the glyph
  (`icon: 'folder'`), so the view has to resolve name → element. That needs
  the row icons of R6 in `icons.jsx` plus a name→component map somewhere —
  `icons.jsx` is the obvious place, or a frozen map in `views/`.

Row values batch e passes: `icon` `folder` / `sliders` / `plug` / `grid` /
`tv` / `padlock`; `label`; `sub`; `go: '›'` on every row; `focus: true` and
`flag: 'Focus'` on row 1; `tag` on the one row that carries it.

Cross-batch (not mine to decide, but `mock.css` already carries the classes,
so one freeze should cover them): a row with no icon at all (14-apps),
`.set-row.idle` (dim, 14), `.set-row.weak` (14), `.set-row.standalone` (40 px
top margin, 07), a `.switch-wrap` trailing control with its own small `bk`
brackets and flag (13, 110 — `ListItem`'s `children` slot covers it), a text
trailing action `<span class="go">Connect</span>` (72 — `go` already takes
any text), and `.dev-row` (70, 72 — v02.css shrinks `.go` to 22 px and moves
the flag to `right: 210px`; `variant` would cover it).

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
`preview` discriminant (the name §4 froze for it):

| `preview` | markup the frame draws | extra data |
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

### R7 — two view names: `settings` and `appearance`

`src/views/index.js` has `rows` only, and `src/registry.js` globs my four
fixtures, which now name `view: 'settings'` (12, 12a, 70a) and
`view: 'appearance'` (08). Until the freeze adds them the app prints its own
"names view … which src/views/index.js does not have" line per frame — honest,
not a crash, and no fixture has to be forked to fix it.

- `settings` — one shape for three frames: `heading` + N `ListItem`s, no top
  bar. A view, not a component: it is `PageHead` (R1) over `ListItem`s with
  the `tag` prop (R2).
- `appearance` — one frame only, and it is the one that needs R3, R4, R5 and
  the six icon-set glyphs of R6. If you would rather not have a
  one-frame view, say so and I will write 08's markup in the frame's own
  component — but that needs your nod, since `views/**` is shared.

## Deviations from the frozen sheets

**None.** Every rule my four frames need already exists in speed.css /
mock.css / v02.css: `.screen.bare`, `.caps`, `.page-title`, `.set-row` (and
its `.row-ico` / `.sub` / `.go` / `.flag` children), `.spec-tag`, `.hint`,
`.group`, `.choices`, `.choice` (+ `.selected`, `.choice-label`, `small`,
`.accent-dot`), `.themeswatch`, `.swatch`, `.glyphs`, `.ico`, `.preview`,
`.preview-veil`, `.mini`, `.layout`, `.settings-panel`, `.t-panel`, `.restore`,
`.btn-secondary`, `.bk` / `.bk-lg`, `.flag`. No type, colour, spacing, size or
focus-bracket value has to change to match a shipped PNG.

## The fixtures

`app/src/fixtures/<frame>.js`, flat, one data-only module per frame, shape and
field names exactly as `01-home.js` and `API.md` §1 / §8:
`export default { id, documentTitle, view, sheets?, caption, screen }`.
`caption` is `{ tag, num, name, note }` — verbatim, and the registry's own
`module.default.id` key. `screen` is `{ variant, topBar, … }`: `variant:
'bare'` and `topBar: null` on all four.

What the two views my frames name read out of `screen` (all four also carry
`heading: { kicker, title }` for `PageHead` — see N1):

- `settings` (12 / 12a / 70a) — `items`: the `SetRow` rows, in order. A row is
  `{ id, icon, label, sub, go, tag?, focus?, flag? }` — `icon` is a glyph name
  the view resolves through `icons.jsx` (§8.A4), `go` is the chevron text, and
  the one focused row carries `focus: true` with a sibling `flag` (§8.A1).
- `appearance` (08) — `items`: three `{ kind: 'group', id, title, items, hint }`
  groups, each item a tile `{ id, preview, image?, glyphs?, label, selected?,
  detail?, focus?, flag? }`; then `preview: { kicker, card: { art, title } }`
  and `action: { label }`. See N2.

`sheets` is `['v02']` on 12a and 70a (the frames link mock.css + v02.css) and
omitted on 08 and 12, as on 01-home.

Asset paths keep the tail the frame markup uses, as `src/assets.js` already
expects — the tail after `/design-system/` for the design system, the tail
under `public/` for artwork: `assets/wallpapers/wallpaper-mosaic.png`,
`assets/wallpapers/wallpaper-crop.jpg`, `artwork/the-last-of-us.jpg`.

## Checks run on the fixtures

- Every fixture default-exports an object with a unique `id` — the registry's
  glob is safe, all five modules (including 01-home) load, and
  `npm run build` passes with them in place.
- Every string in the four fixtures appears verbatim in its `.html` frame —
  captions, numbering, labels, subs, hints, the two `spec-tag` pills, checked
  by script, `›` / `·` / `—` included.
- No colour, font size or radius literal anywhere in the fixture data, per the
  v0.3-deferral rule: nothing like `#hex`, `rgba(`, `var(--`, `px` or a numeric
  size key. `Screen`'s `variant`, the two `sheets` names and the `preview`
  discriminant are the only class-family words, and those are what
  `Screen.jsx` / `sheets.js` / `API.md` already name in their own comments.
- None of my four frames draws a row head, so the P0-5 stale-baseline check
  has nothing to say about them; their `.html` and `.png` are byte-identical
  between the old bases and `eda0614`.
## Open after §8 — field names the adjudication does not spell out

**N1 — the `PageHead` field.** §8.A3 says the `settings` view is "bare screen,
`PageHead`, `items` (a group is `{ kind: 'group', title, items, hint }` inside
`items`), `hint`" — it names the component but not the field. §8.A4's field
list does not carry it either, and `rows`' `screen.page` (h1 + tag + summary)
is a different thing. All four of my frames use `heading: { kicker, title }`,
where `kicker` is the `.caps` line and `title` the `h1.page-title`. Please
confirm that name, or rename it in pass 2, so the writer and the fixtures agree
on the first try.

**N2 — the `appearance` view's own fields.** §8.A3 names the shape only. The
freeze gives one group shape, so 08 uses it:

    screen.items = [
      { kind: 'group', id, title,
        items: [ { id, preview, image?, glyphs?, label, selected?, detail?,
                   focus?, flag? } ],
        hint?: { text } },
      ...
    ]
    screen.preview = { kicker: 'Preview', card: { art, title } }
    screen.action  = { label: 'Restore defaults' }

`action` follows §8.A4's `action: { label }`; the `Button` variant is the
view's business, so the `variant` field I had is gone. `preview` is §4's
`ChoiceTile` discriminant *inside a tile* and the preview panel *at screen
level* — say if the screen-level one should be renamed.

**N3 — a plain settings row carries no `kind`.** §8.A3 gives `kind: 'group'`
for grouped items but nothing for an ungrouped row, and 12 / 12a / 70a are
flat lists. My rows therefore have no `kind`; if the writer wants every entry
discriminated, one line from you and it is a two-minute edit.

## Port — 08-appearance (pass 2), 0 differing pixels

Owned files, all new, nothing shared edited:

    src/views/AppearanceView.jsx               the `appearance` view
    src/components/appearance/ChoiceGroup.jsx
    src/components/appearance/ChoiceTile.jsx
    src/components/appearance/PreviewPanel.jsx
    src/components/appearance/Button.jsx
    src/components/appearance/icons.jsx        the six icon-set glyphs + ICON_SETS

No stylesheet. mock.css already carries every rule 08 draws with - `.layout`,
`.settings-panel`, `.group`, `.choices`, `.choice`, `.themeswatch`, `.swatch`,
`.glyphs`, `.ico`, `.hint`, `.preview`, `.preview-veil`, `.mini`, `.restore`,
`.t-panel`, `.bk` - so this family ships no `src/css/` file and needs no glob
from `main.jsx`.

Number, from `node scripts/export.mjs 08-appearance 01-home` on `3c865fa`
halfway through the run, so `appearance` was registered by the writer's glob:

    08-appearance  differing pixels 0 of 2073600, max channel delta 0
    01-home        differing pixels 0 of 2073600, max channel delta 0

The earlier figure on its own:

    08-appearance  differing pixels 0 of 2073600, max channel delta 0

The one temporary edit was `src/views/index.js`, to register the view for the
run - it is reverted and the commit carries new files only. `01-home` was
re-exported after the revert and is still 0 of 2073600.

### For the writer

- **Registration needs nothing now**: `views/index.js` globs `./*.jsx` and a
  `<Name>View.jsx` registers under `<name>`, so `AppearanceView.jsx` is already
  the `appearance` view. No shared-layer entry 08 needs.
- **`Card` `mini`** needed no change: `variant` already lands on the card
  element's class list, so `PreviewPanel` renders
  `<Card variant="mini" {...card} />` and `.mini .art` / `.mini .title` apply.
- **`PageHead`** has not landed, so `AppearanceView` draws the heading with the
  shared `PageTitle` and the `.caps` kicker as one line of its own. When
  `PageHead` lands, both lines become `<PageHead {...screen.heading} />` -
  `screen.heading` is `{ kicker, title }`. The group hints already use the
  shared `Hint`.
- **Glyphs (R6), split by family**: the six icon-set glyphs (`set-a` /
  `set-b`) are landed in `src/components/appearance/icons.jsx` under
  `ICON_SETS`, per §9 ("icons live per family"). The six settings row icons
  went the same way through batch c - `src/components/settings/icons.jsx`,
  `ROW_ICONS`, ids `folder` / `appearance` / `plug` / `apps` / `tv` / `lock`.

## Rebase onto the integration tip — `26cfc72`

Batch c's `settings` view and its 12 / 12a / 70a fixtures landed in the tip
while this branch carried its own copies of those three, so the rebase had
add/add conflicts in exactly those files. Resolved by **taking the tip's
versions**: they are the same three frames, expressed in the field names that
view actually reads (`page` for the page head, `variant: 'set-row'` on a row,
and the settings family's glyph ids `folder` / `appearance` / `plug` / `apps` /
`tv` / `lock`). One owner for those fixtures, and no second shape for the same
page.

So this branch now adds only the appearance family:

    src/views/AppearanceView.jsx
    src/components/appearance/{Button,ChoiceGroup,ChoiceTile,PreviewPanel,icons}.jsx
    src/fixtures/08-appearance.js
    DEMAND-batch-e.md

`git diff origin/design/screens-2 -- docs/product/mocks` is those files and
nothing else.

Numbers, `node scripts/export.mjs 08-appearance 12-settings 12a-settings-lock
70a-settings-devices` on `26cfc72`:

    08-appearance       differing pixels 0 of 2073600, max channel delta 0
    12-settings         differing pixels 0 of 2073600, max channel delta 0
    12a-settings-lock   differing pixels 0 of 2073600, max channel delta 0
    70a-settings-devices differing pixels 0 of 2073600, max channel delta 0

    4 of 4 frames identical to their reference PNG

The six settings row icons are no longer an open ask either: batch c landed
them in `src/components/settings/icons.jsx` under `ROW_ICONS`, with the ids the
three fixtures use.
