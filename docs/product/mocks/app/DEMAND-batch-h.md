# Batch h — pinPage family owner (112, 113)

Base: `origin/design/screens-2` @ `26cfc72` (API.md §9, the parallel-build ruling).
Branch: `design/mocks-react/h`, pushed to `origin`.

| Frame | Fixture | View |
| --- | --- | --- |
| `112-pin-set` | `src/fixtures/112-pin-set.js` — mine | **`pinPage` — mine** |
| `113-pin-confirm` | `src/fixtures/113-pin-confirm.js` — mine | **`pinPage` — mine** |
| `11-search`, `11-search-keyboard` | from the integration tip — batch m | `search` — batch m |
| `110-lock-settings` | from the integration tip — batch c | `settings` — batch c |

My branch adds only the `pinPage` family and its two fixtures; the 11 and 110
fixtures I wrote in Phase A were replaced at the rebase by the merged ones from
batches m and c.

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

### Registration — none needed any more

`views/index.js` globs `./*.jsx` and registers `PinPageView.jsx` under both
`PinPage` and `pinPage` (API.md §9, landed in `9466a8d`), so the fixture's
`view: 'pinPage'` resolves with no shared-file edit. Nothing else to register:
`main.jsx` needs no entry (no family stylesheet), `icons.jsx` needs none (no
glyphs), `sheets.js` already has `v02` and `lock`.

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

## 2. Verification — 0 differing pixels, four frames

Rebased onto `origin/design/screens-2` @ `26cfc72`; numbers in §5. No
registration edit is needed for the run — the view file registers itself, and
`app/out/` / `app/dist/` are gitignored.

## 3. The other three frames — fixtures now from the tip

- `11-search`, `11-search-keyboard` — batch m's `search` view and its fixture
  files are in the integration tip; my Phase-A copies conflicted at the rebase
  and were dropped in favour of them. Verified 0 differing pixels on `26cfc72`.
- `110-lock-settings` — batch c's `settings` view and its fixture file are in
  the integration tip, same resolution. Verified 0 differing pixels on `26cfc72`.

The glyphs my Phase-A list asked for (`lock`, `lock-keyhole` for 110) landed
through the settings batch / `icons.jsx` in the shared backlog; nothing on that
list is open from this family.

## 4. Notes for the sibling PIN work (batch g, `lock` 100–103)

`LockMessage` and `PinDots` and `PinKeypad` are in `src/components/pinPage/` and
take the frozen field shapes (`tone`, `{ length, filled }`, `{ container, keys }`
with `focus` on the key). Batch g's `lock` view can import them or write its own;
if it imports, the two props not drawn by 112/113 are `LockMessage`'s 102 `!`
(API.md §5 E — an `icon` prop, absent now) and `PinKeypad`'s `weak` / `disabled`
for the 103 cooldown. Neither is needed here, so neither is added.

## 5. Status

Changed: `src/views/PinPageView.jsx`, `src/components/pinPage/{PageHead,PinDots,LockMessage,PinKeypad,Hint}.jsx`,
`src/fixtures/{112-pin-set,113-pin-confirm}.js` and this doc. Nothing else — the
11 and 110 fixtures come from the integration tip, and no shared file is touched.

Verified on `26cfc72`:

```
$ node scripts/export.mjs 112-pin-set 113-pin-confirm 11-search 110-lock-settings
112-pin-set        differing pixels 0 of 2073600, max channel delta 0
113-pin-confirm    differing pixels 0 of 2073600, max channel delta 0
11-search          differing pixels 0 of 2073600, max channel delta 0
110-lock-settings  differing pixels 0 of 2073600, max channel delta 0
4 of 4 frames identical to their reference PNG
```

Fixture strings checked against the frame HTML (every caption/label/message/
hint/kicker string present; `⌫` is U+232B in both frames).
Not verified: the rest of the 59 frames — not mine.
