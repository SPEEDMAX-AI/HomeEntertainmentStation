# Component demand list — batch h

Frames: `11-search`, `11-search-keyboard`, `110-lock-settings`, `112-pin-set`.
Base: `origin/design/screens-2` @ `eda0614` (API.md frozen at `1e6c146` + §8 adjudications).
Fixtures: `app/src/fixtures/<frame>.js` — flat `.js`, `01-home.js` template, registry-globbed.
Pass 2 — **fixtures are aligned to the frozen API; the port has not started** (waiting for pass 2's sha).

## 1. Settled by API.md — nothing further asked

| Ask from my Phase-A list | Where API.md settles it |
| --- | --- |
| QWERTY keyboard | §4 `KeyGrid` (QWERTY, `11-search-keyboard`), §8 A3 `search` view |
| Query box | §4 `QueryBox` |
| Search results | §8 A3 `search` — top bar, QueryBox, results, optional KeyGrid |
| Settings page header | §4 `PageHead`; §8 A3 `settings` view for 110 |
| Hint line | §4 `Hint`; §8 A4 `hint: { text, variant }` |
| Switch + its focus | §4 `Switch` (66×36, `on`, holds its own focus); §2 switch flag left −18 |
| PIN dots + message | §4 `PinDots`, `LockMessage` (`tone`); §8 A3 `pinPage` for 112 |
| Accent `OK` key | §4 `Keypad` — `keys (id, label, kind)`, delete glyph U+232B |
| Icons by name | §8 A4 `icon: '<name>'` resolved by the view through `icons.jsx`; §4/A5 glyphs land through the single writer |
| Focus shape | §8 A1 `focus: true` + sibling `flag` (not the `{ id, flag }` object) |
| Clock | §1 literal `'21:15'` string prop |

So the four fixtures have **no open component ask**. What is left is field naming where API.md is
silent, and the sibling batches currently disagree with each other — worth adjudicating once
before pass 2 writes the views.

## 2. Re-raises against API.md

### R1 — `PageHead`'s field: three workers, three names
§1 sanctions a top-level `page`; the doc does not say which one the views read.

- **mine (110, 112):** top-level `page: { crumbs: 'Menu › Settings › Lock screen', title }` — one
  string, because that is what `.caps` draws; splitting it is presentation.
- batch d (`13-plugins`, `07-add-folder-empty`): `screen.caps` + `screen.pageTitle`.
- batch i (`113-pin-confirm`): `screen.breadcrumb: ['Menu', 'Settings', 'Lock screen']` +
  `screen.pageTitle`.

One decision fixes 110, 112, **113**, 07, 12, 12a, 13, 14, 70a. 112 and 113 are the same page
and should share the field. I will adapt to whatever wins.

### R2 — `settings` row list: `items` (mine) vs `rows` (batch d)
§8 A3 says `items` (a group is `{ kind: 'group', title, items, hint }` inside `items`); d's
`13-plugins.js` uses `rows`. Mine follows §8: `items`, entries `{ kind: 'row', … }`.

### R3 — a switch row's control shape
§4 gives `Switch` a component and §2 says the switch holds the focus, but not the fixture
field. Mine: `control: { kind: 'switch', on: true, focus: true, flag: 'Focus' }` — d's
`control: { kind: 'switch', on }` with the withdrawn `focus: { id, flag }` object replaced by
the §8 A1 shape. And `SetRow`'s chevron: mine `go: '›'` (the name `ListItem.jsx` already uses);
§4 calls it “chevron”.

### R4 — one PIN block for 112 / 113 / 100–103
§8 A3 splits `pinPage` from `lock` over the same three components, and the three fixtures
today speak different shapes:

- **mine (112):** `pin: { length: 4, filled: 2 }`, `message: { text }`, `keypad: { container: 'pin-pad', keys }`, `hint: { text, variant: 'lock-hint' }`
- batch g (100–103): `pin: { length, filled }`, `message: { text, tone }`, `keypad: { keys, focus: '1', focusEmphasis: 'full', disabled }`, and it calls the extra line a variant (`variant: 'bare lock-bg'`) with `brand`/`clock` on `screen`
- batch i (113): `pin: { length, filled, message, keypad, hint }`, `message` a bare **string**, `keypad { container, keys }`, and the keys carry `{ label, focus, flag, confirm }` with no `id`/`kind`

Mine merges what g and i agree on (`pin { length, filled }`, `keypad { container, keys }`, keys
with `id`/`label`/`kind` per §4, `focus: true` + `flag` on the key per §8 A1, `message` as the
`{ text, tone }` object g uses so `LockMessage`'s `tone` has a home) and adds §8 A4's
`hint: { text, variant }`. **Ask: one PIN shape for 112, 113 and 100–103** — if pass 2 picks
mine, g and i flip; if it picks one of theirs, I flip 112.

### R5 — `search` view field names (silent; batch h only)
Mine: `screen.query { value, caret }` → QueryBox; `screen.row { title, meta, cards }` → Row;
`screen.keyGrid { rows }` → KeyGrid, rows with optional `offset: 'mid' | 'low'` and keys
`{ label, width: 'w2'..'w5', focus, flag }`. KeyGrid keys carry no `id` (letters, `space`,
Clear/Done have no action id to speak of); the PIN keys do, per §4.

### R6 — a key's focus: §8 A1 vs §4
§8 A1 says focus is `focus: true` + `flag` on the element that draws it — my fixtures put it
on the key (`{ id: '3', label: '3', focus: true, flag: 'Focus' }`). §4 lists `Keypad` props
`focus`, `weak`, `disabled`, `size`, which reads like the pad carrying the focused key's id;
batch g's fixture does exactly that (`keypad.focus: '1'`). If pass 2 implements the pad-level
form, say so and I flip 112 (g and i would need to as well). `weak` for the cooldown (103) is
§4's word, and g's `focusEmphasis: 'full'` predates it.

## 3. Glyphs to add to `icons.jsx` (the one additive file)

`icons.jsx` today has `SearchIcon`, `SettingsIcon`, `ErrorIcon`. My frames need two more — the
top-bar search/gear and the query-box magnifier are already there (the query box draws the
same
path at 32 px via `.query-box .ico`). Both are drawn 30×30 by `.set-row .row-ico`, with
`viewBox="0 0 24 24"`, `fill="none"`, `stroke="currentColor"`, `stroke-width="1.8"`,
`stroke-linecap="round"` `stroke-linejoin="round"`.

- `lock` (110 row 1): `<rect x="4.5" y="10.5" width="15" height="9.5" rx="2"/><path d="M8 10.5V8a4 4 0 0 1 8 0v2.5"/>`
- `lock-keyhole` (110 row 2): `<path d="M12 4.5a3.5 3.5 0 0 0-3.5 3.5v1H7.5v11h9v-11h-1V8A3.5 3.5 0 0 0 12 4.5Z"/><circle cx="12" cy="14" r="1.4"/>`

## 4. Fixture conformance

- **No colour, font size or radius in fixture data.** What the four files hold: words, frame
  state (`meta: 2`, `meta` count, `pin.filled: 2`, `on: true`, `caret`), API names (`'w2'..'w5'`,
  `'mid'`/`'low'`, `'bare'`, `'bare pin-page'`, `'search'`, `kind` words) and `assets.js` tails.
- **Focus** is `focus: true` + `flag` on the element that draws it (card, key, switch) — §8 A1.
- **Clock** literal `'21:15'` in both 11 fixtures (§1).
- **Sheets**: `[]` on the 11s, `['v02', 'lock']` on 110/112 (the HTML frames' own `<link>` order).
- **Deferred v0.3 defects (§5)**: no progress bar or framed list row (B/C) appears in these four
  frames, and no `.screen.dense` (D). The one token they touch is `.switch.on` (E): `on: true`
  is state, the colour stays `speed.css`.
- **Stale-baseline check** (to run in pass 2): `11-search` is the only frame of mine with a row
  head. `mock.css` on this tree carries the P0-5 rule (`.row h2` Instrument Sans 500, sentence
  case, 28 px; `.meta` 20 px `--ink-2`); `RowHead.jsx` keeps `className="dot-txt"`, which the
  more specific `.row h2` overrides. The export has to show `Results` in sentence case.

## 5. Status

Changed: the four `app/src/fixtures/<frame>.js` files adapted to API.md (view names `search` /
`settings` / `pinPage`, `page`, `items`, `hint { text, variant }`, `pin { length, filled }`,
`keypad { container, keys }` with `id`/`label`/`kind`, `keyGrid`), and this list. Branch rebased
onto `1e6c146` (fast-forwarded to `eda0614`, which is `1e6c146` + the §8 adjudications).
Verified: fixtures parse as JS data; every caption / label / sub / hint / note / documentTitle
string checked against its frame HTML (110 strings checked, 108 present; the 2 misses are the
clock's `21:15` in the two 11 fixtures, which the HTML draws as `21` + `dcolon` + `15`).
`'lock-hint'` is a CSS class word, not on-screen text, so it is not in that count.
Not verified: the export and the pixel diff — pass 2 has not run. Row-head type, the three
focus-pill positions and the keyboard geometry are all still unmeasured.
