# Batch h — pinPage family owner, and the three other fixtures

Base: `origin/design/screens-2` @ `d8f40cf` (API.md §9, the parallel-build ruling).
Branch: `design/mocks-react/h`.

| Frame | Fixture (mine) | View owner |
| --- | --- | --- |
| `112-pin-set` | `src/fixtures/112-pin-set.js` | **`pinPage` — mine** |
| `113-pin-confirm` | `src/fixtures/113-pin-confirm.js` | **`pinPage` — mine** |
| `11-search`, `11-search-keyboard` | `src/fixtures/11-search*.js` | `search` — batch m |
| `110-lock-settings` | `src/fixtures/110-lock-settings.js` | `settings` — batch c |

## 1. The `pinPage` family — what I added

New files only; no existing shared file edited (`views/index.js`, `registry.js`,
`main.jsx`, `sheets.js`, `assets.js`, `mock.css`, `speed.css`, `Keypad.jsx`,
`icons.jsx` untouched).

```
src/views/PinPageView.jsx              the view: Frame > Screen > PageHead + .lock-wrap
src/components/pinPage/PageHead.jsx     kicker (.caps) + title (.page-title h1)
src/components/pinPage/PinDots.jsx      .lock-dots / .pin-dot[.on]
src/components/pinPage/LockMessage.jsx  .lock-msg[.err]  (tone: 'info' | 'error')
src/components/pinPage/PinKeypad.jsx    .pin-pad > .key[.confirm][.focus] + brackets + flag
src/components/pinPage/Hint.jsx         .lock-hint (variant prop)
src/fixtures/113-pin-confirm.js         new fixture (batch i hands 113 over)
```

**No family stylesheet.** Every rule these two frames draw already lives in
`mock.css` (`PageHead`, `.key`, `.flag`), `lock.css` (`.lock-dots`,
`.pin-dot`, `.lock-msg`, `.pin-pad`, `.lock-hint`, `.pin-page` column
alignment) and `speed.css` (`.bk` brackets), so an empty `pinPage.css` would be
noise. If the writer prefers a `src/css/pinPage.css` for consistency, it can be
created empty.

**No glyphs.** Neither frame draws an icon: the delete key is the character
U+232B (⌫) in the key's label, per API.md §4. (The `lock` / `lock-keyhole`
glyphs in my earlier list belong to 110 — the `settings` view, batch c.)

### Registration lines for the stage-0 writer

Until `views/index.js` globs `./*.jsx` (API.md §9 step 1), it needs:

```js
import { PinPageView } from './PinPageView.jsx';
// inside VIEWS:
  pinPage: PinPageView,
```

That is the only shared-file line my family needs. `main.jsx` needs none (no family
css); `icons.jsx` needs none (no glyphs); `sheets.js` already has `v02` and `lock`.

### Frozen field names, as the fixtures now speak them

- `page { kicker, title }` — `kicker: 'Menu › Settings › Lock screen'`, `title: 'Set a PIN' / 'Type it again'`
- `pin { length: 4, filled }` — 112 has `filled: 2`, 113 has `filled: 1`
- `message { text, tone }` — `Pick 4 digits` / `Same 4 digits again`, tone omitted (default `'info'`; `'error'` draws `.lock-msg.err`)
- `keypad { container: 'pin-pad', keys }` — 12 keys in visual row-major order, `{ id, label, kind }`, `kind` omitted for digits, `'delete'` for `⌫`, `'confirm'` for `OK`
- key focus: `focus: true` + `flag: 'Focus'` on the key itself (API.md §8 A1; no pad-level id) — 112 focuses `3`, 113 focuses `5`
- `hint { text, variant: 'lock-hint' }`
- both fixtures: `view: 'pinPage'`, `sheets: ['v02', 'lock']`, `screen.variant: 'bare pin-page'`, `topBar: null`

No colour, font size, radius or geometry number in the fixtures or the components:
every value is `mock.css` / `lock.css` / `speed.css`.

## 2. Verification — 112 and 113, 0 differing pixels each

```
$ node scripts/export.mjs 112-pin-set 113-pin-confirm
112-pin-set      differing pixels 0 of 2073600, max channel delta 0
113-pin-confirm  differing pixels 0 of 2073600, max channel delta 0
2 of 2 frames identical to their reference PNG
```

The run needed `pinPage: PinPageView` in `src/views/index.js`; I applied that
line in the working tree to run the export and then **reverted it**, because
`views/index.js` is a shared file. The committed tree therefore carries the
family files only — the export above is what the writer's registration commit
will produce. (`app/out/` and `app/dist/` are gitignored and not committed.)

## 3. The other three fixtures

- `11-search`, `11-search-keyboard` — data follows the shape `search` will read:
  `variant: 'search'`, `topBar` (wordmark, `search.active`, `settings: {}`,
  `net`, `clock: '21:15'`), `query { value, caret }`, `row { title, meta: 2, cards }`
  with `kind: 'Movie' / 'Game'`, and `keyGrid { rows }` (`offset: 'mid' | 'low'`,
  `width: 'w2'..'w5'`, focus on the key). Batch m owns the view and can tell me
  if the field names differ.
- `110-lock-settings` — data follows API.md §8 A3: `page { kicker, title }`,
  `items` with `{ kind: 'row' }` entries, `control { kind: 'switch', on: true,
  focus: true, flag: 'Focus' }` on the first row, `go: '›'` on the second,
  `hint { text }`, `sheets: ['v02', 'lock']`. Batch c owns the `settings` view.
  It still needs the `lock` and `lock-keyhole` glyphs (exact paths below) and
  the `Switch` component — both in batch c's and my original lists.

Glyphs 110 asks for (`icons.jsx`, 30×30 `.set-row .row-ico`, `stroke-width 1.8`,
round caps/joins, `viewBox="0 0 24 24"`):

- `lock`: `<rect x="4.5" y="10.5" width="15" height="9.5" rx="2"/><path d="M8 10.5V8a4 4 0 0 1 8 0v2.5"/>`
- `lock-keyhole`: `<path d="M12 4.5a3.5 3.5 0 0 0-3.5 3.5v1H7.5v11h9v-11h-1V8A3.5 3.5 0 0 0 12 4.5Z"/><circle cx="12" cy="14" r="1.4"/>`

## 4. Notes for the sibling PIN work (batch g, `lock` 100–103)

`LockMessage` and `PinDots` and `PinKeypad` are in `src/components/pinPage/` and
take the frozen field shapes (`tone`, `{ length, filled }`, `{ container, keys }`
with `focus` on the key). Batch g's `lock` view can import them or write its own;
if it imports, the two props not drawn by 112/113 are `LockMessage`'s 102 `!`
(API.md §5 E — an `icon` prop, absent now) and `PinKeypad`'s `weak` / `disabled`
for the 103 cooldown. Neither is needed here, so neither is added.

## 5. Status

Changed: `src/views/PinPageView.jsx`, `src/components/pinPage/{PageHead,PinDots,LockMessage,PinKeypad,Hint}.jsx`,
`src/fixtures/{112-pin-set,113-pin-confirm,110-lock-settings}.js` (fixtures only;
`11-search*.js` unchanged this round). No shared file.
Verified: `node scripts/export.mjs 112-pin-set 113-pin-confirm` → **0 differing
pixels of 2073600, max channel delta 0** for both (registration line applied in
the working tree for the run, then reverted). Fixture strings checked against
the frame HTML (112 + 113: every caption/label/message/hint/kicker string
present; `⌫` is U+232B in the 113 frame).
Not verified: 11-search / 11-search-keyboard / 110-lock-settings pixel diffs —
their views belong to batch m and batch c and are not on this branch.
