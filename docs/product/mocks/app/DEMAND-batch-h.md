# Component demand list — batch h

Frames: `11-search`, `11-search-keyboard`, `110-lock-settings`, `112-pin-set`.
Base: `origin/design/screens-2` @ `40d6fd9` (branch `design/mocks-react/h`).
Fixtures (data-only `.js`, flat, registry-globbed):

- `app/src/fixtures/11-search.js`
- `app/src/fixtures/11-search-keyboard.js`
- `app/src/fixtures/110-lock-settings.js`
- `app/src/fixtures/112-pin-set.js`

Rewritten after reading `app/README.md` and the stage-0 components: the first version of this
list asked for things stage 0 already ships (§1) and is now a delta on the frozen contract.

## 1. Covered by stage 0 — no ask

| What my frames need | Stage 0 provides |
| --- | --- |
| Caption strip | `Frame` + `Caption` `{ tag, num, name, note }` — my four captions are verbatim |
| Screen variants | `Screen variant` — `'search'` (11×2), `'bare'` (110), `'bare pin-page'` (112) |
| Top bar | `TopBar` exactly: `wordmark`, `search: { active: true }` (accent dot), `settings: {}`, `net: { online: true }`, `clock: '21:15'` as a literal string prop (your point 4 answer; the `dcolon` stays in `TopBar`) |
| Results row | `Row { title, meta, cards }` + `RowHead` + `Card { art, title, kind, focus, flag }`; `art` is the `assets.js` tail `artwork/the-last-of-us.jpg`; `kind: 'Movie' / 'Game'` already a `Card` prop |
| Focus marks | `FocusRing size='lg'` on the card tile, `size='sm'` on a key and on the switch. The three pill placements are CSS (`.flag` inside `.tile`; `.key .flag`; `.switch-wrap .flag`) — no prop needed **provided** each host renders the pill inside that box (see A2) |
| Alphabet keyboard | `Keypad container='kb'` with `rows [{ offset: 'mid' \| 'low', keys }]` and `Key { label, width: 'w2'..'w5', focus, flag }` — this is exactly what `11-search-keyboard` needs; the API answered §3.1 of my Phase-A list |
| PIN pad | `Keypad container='pin-pad'` + `keys` (the flat list) |
| Settings rows | `ListItem variant='set-row' { label, sub, go, icon, focus, flag }` — covers label / sub / `›` of both rows in 110 |
| Extra sheets | `SHEETS` already has `'v02'` and `'lock'` → my two v0.2 fixtures list `sheets: ['v02', 'lock']` in the HTML frame's order |
| Clock | literal `clock: '21:15'`, `useClock()` only the dev fallback — matches both 11 frames |

`Dialog`, `ProgressBar` and the poster/weak/dense/retry states are not used by this batch
(`11-search` is the only frame of mine with a row head, and it carries no progress bars).

## 2. Asks — still missing after reading stage 0

Each one already has its CSS in `mock.css` / `lock.css` / `speed.css`; nothing here needs a new
colour, size or radius.

### A1 `Key` — the accent confirm key (112 `OK`)
`Key` takes `{ label, width, focus, flag }`; `.pin-pad .key.confirm` (`--accent` fill/border,
`--accent-ink`) has no way in. Ask: a `confirm` prop (or `variant: 'confirm'`) adding the
`confirm` class. My fixture carries `{ label: 'OK', confirm: true }` — state, not a colour.

### A2 `Switch` — new component, not among the nine
110's row 1 ends in the switch and **the focus is on the switch, not the row**. Props suggested:
`{ on, focus, flag }`. Markup the CSS expects:

```jsx
<span className={focus ? 'switch-wrap focus' : 'switch-wrap'}>
  {focus ? <FocusRing size="sm" /> : null}
  {flag ? <span className="flag">{flag}</span> : null}
  <span className={on ? 'switch on' : 'switch'} />
</span>
```

`.switch` / `.switch.on` (knob `24px` under `.set-row`, `66×36`) are in `speed.css` + `mock.css`,
and `.switch-wrap .flag` is the third pill placement: the `Focus` pill sits **left** of the
switch (`right: 100%; margin-right: 18px`). That rule only works if the pill is a child of
`.switch-wrap` — so the pill cannot be left to the view. A plain `Toggle`/`Switch` name is fine;
my fixture only needs `{ on, focus, flag }` to reach it.

### A3 `QueryBox` — new component, not among the nine
Both 11 frames draw it (`value: 'last'`, `caret: false` on `11-search`, `true` on
`11-search-keyboard`). Props `{ value, caret }`. Markup: `.query-box` > `.ico` svg + `<span>` with
the text and, when `caret`, `<span className="caret" />`. CSS `.query-box`, `.query-box .ico`
(32 px), `.query-box .caret` (3×42) + `speed.css .caret` exist. Note the query box's glyph is the
same magnifier as `SearchIcon` but sized by CSS: `SearchIcon`'s fixed `width="18" height="18"`
is overridden by `.query-box .ico`, so either reuse it with the class or add a size-less variant.
The box is never focused in my frames.

### A4 `PageHead` — crumbs + page title (110, 112)
`.caps` (`Menu › Settings › Lock screen`) over `.page-title` (`Lock screen` / `Set a PIN`).
Props `{ crumbs, title }`. `mock.css` already sizes `.caps` 20 px and `.page-title` 52 px;
`.pin-page-title` in 112 is an exact duplicate of `.page-title` and carries nothing.
Other settings pages in the 59 should share this.

### A5 `PinDots` + `PinMessage` — new, shared with the 100–103 / 113 batches
112 shows `dots { count: 4, filled: 2 }` and one message line (`Pick 4 digits`). `Keypad` only
covers the `.key` grid. Markup: `.lock-dots` > `.pin-dot` / `.pin-dot on`, then `.lock-msg`.
The lock screen's centred variant (`.err` red line on `102`, `.lock-msg` centred when not under
`.pin-page`) belongs to whichever batch ports 100–103; folding one component in the union avoids
two versions of the same three divs.

### A6 `Hint` — the line under a page (110, 112)
Two shapes in CSS, same voice: `.hint` (110: `max-width 1080`, `--ink-2`) and `.lock-hint`
(112: `max-width 900`, `--ink-3`, inside `.lock-wrap`, left under `.pin-page` / centred on the
lock screen). Ask: one `Hint { text, variant }` or view-owned; either is fine as long as the
fixture stays text-only.

### A7 Icons by name (110) — keeps fixtures data-only
`ListItem`'s `icon` prop takes an **element** (`e.g. the .row-ico svg`); a fixture is data and
cannot build JSX, so 110's two row glyphs have no way in. My fixtures name them (`icon: 'lock'`,
`icon: 'lock-keyhole'`) and expect the view or a small `ICONS` map in `icons.jsx` to resolve the
name. Two glyphs to add there (additive, per the file's own header), exact paths from 110:

- `lock`: `<rect x="4.5" y="10.5" width="15" height="9.5" rx="2"/><path d="M8 10.5V8a4 4 0 0 1 8 0v2.5"/>`
- `lock-keyhole`: `<path d="M12 4.5a3.5 3.5 0 0 0-3.5 3.5v1H7.5v11h9v-11h-1V8A3.5 3.5 0 0 0 12 4.5Z"/><circle cx="12" cy="14" r="1.4"/>`

Both are 30×30 `.row-ico` in a settings row, `stroke-width 1.8`, round caps/joins.

### A8 Three views (shared files — asked for, not written)
`src/views/index.js` only has `rows`. My fixtures name `view` and leave the shapes to the layer:

- `search` — reads `screen { variant, topBar, query, row?, keyboard? }` → Screen + TopBar +
  QueryBox + either `<Row {...row} />` or `<Keypad container="kb" {...keyboard} />`.
- `settings` — reads `screen { variant, topBar, header, rows, hint }` → Screen + (TopBar) +
  PageHead + the `ListItem` list (rows carrying `switch` render A2 as the child) + Hint.
- `pin` — reads `screen { variant, topBar, header, pin: { dots, message, pad, hint } }` →
  Screen + PageHead + PinDots/PinMessage + `<Keypad {...pin.pad} />` + Hint.

If the frozen names are different (e.g. one `settings` view for both 110 and 112), I adapt the
fixtures — no objection from me, these are just the keys my data already has.

## 3. Rules from your Phase-B message

- **No colour / font size / radius in fixtures.** Checked: the four fixtures hold words, numbers
  that are frame state (2 digits in, 2 results, `filled: 2`) and API names (`'w2'..'w5'`,
  `'mid'`, `'low'`, `'bare pin-page'`). The numeric `width` / `offset` / repo-relative asset
  paths from my Phase-A JSON are gone — they are `assets.js` tails and the frozen Key/Keypad
  names now.
- **`clock` is a literal string prop** — `'21:15'` in both 11 fixtures, `TopBar` keeps `dcolon`.
- **No accepted defect is in my fixtures.** None of the four frames draws a progress bar, a
  framed list row, a `.screen.dense` card, a `--ink-3`/`--panel`/`.switch.on` token, or lock
  `102`'s red `!`, so nothing here depends on the v0.3 list being fixed or preserved. The one
  state that touches a v0.3 token is 110's switch: `on: true` is state, the colour of `on` stays
  `speed.css .switch.on`.
- **Stale-baseline check (not run yet — Phase B):** on this tree `mock.css` carries the P0-5 rule
  (`.row h2` Instrument Sans 500, sentence case, 28 px; `.meta` 20 px `--ink-2`). `RowHead.jsx`
  still writes `className="dot-txt"` on the `<h2>`, and `.row h2` (0,1,1) outranks `.dot-txt`
  (0,1,0), so the row head must come out Instrument Sans `Results` + count `2`. `11-search` is
  the only frame of mine with a row head, so it is the one that proves it in the export.

## 4. Questions re-raised

1. **`Key.confirm`** — my fixture uses `confirm: true` (state); say the word if the frozen API
   prefers `variant: 'confirm'`.
2. **`Switch` focus** — confirmed from the frame that the brackets wrap the switch itself
   (`.switch-wrap.focus`, an inline-flex box sized to the 66×36 switch) and the pill sits left of
   it; the component must own both, not the view.
3. **`PinDots`/`PinMessage`** — overlaps batch 100–103/113; better folded once in the union than
   written twice.
4. **`ListItem.icon`** — element (stage 0 today) vs name (keeps fixtures data-only). I asked for
   a name; I can live with either if the mapping lives in one place.
5. **View names** `search` / `settings` / `pin` are mine; adapt on freeze.

## 5. Status — Phase A moved, Phase B still gated

Changed: four fixtures at `app/src/fixtures/<frame>.js` (flat, `.js`, registry-globbed),
this list at `app/DEMAND-batch-h.md`; the per-batch `fixtures/` and `component-demand/` folders
are gone. Branch rebased onto `origin/design/screens-2` @ `40d6fd9`.
Verified: fixtures parse as JS data; every caption / label / sub / hint / note / documentTitle
string was checked against its frame HTML (116 strings checked, 114 present; the 2 misses are
the clock's `21:15`, which the HTML draws as `21` + `dcolon` + `15` — the literal prop you
called out in point 4).
Not verified: the export and the pixel diff (Phase B is gated), so the row-head type, the focus
pill positions and every other still difference are still unmeasured.
