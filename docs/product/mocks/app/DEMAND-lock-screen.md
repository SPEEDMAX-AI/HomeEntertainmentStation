# Component demand — lock screen frames (batch g: 100–103)

Phase A deliverable, re-cut onto the frozen API base `origin/design/screens-2`
@ `1e6c146` (`docs/product/mocks/app/API.md`). Frames: `100-lock-empty`,
`101-lock-typed`, `102-lock-wrong`, `103-lock-cooldown`
(`docs/product/mocks/<frame>.html` + `.png`). Their CSS is `lock.css` on top of
`mock.css`. Data-only fixtures sit in `docs/product/mocks/app/src/fixtures/<frame>.js`
in the `01-home.js` shape (`id`, `documentTitle`, `view`, `sheets`,
`caption { tag, num, name, note }`, `screen`), with the lock-specific state under
`screen`. `view: 'lock'` is final (API.md A3).

## 0. Frozen-API outcome (API.md at `1e6c146` + A1-A7 in `eda0614`)

Settled in my favour: the `lock` view (A3); `LockHeader` + `DotClock` (one
`.dcolon` shared with `TopBar`); `PinDots`; `LockMessage` with a `tone` prop and
`icon` absent until v0.3 E; `Keypad` with `keys` (id, label, kind) / `focus` /
`weak` / `disabled` / `size`, delete glyph U+232B as the character; `sheets:
['lock']`; pinned `clock: '21:15'`. The fixtures now use `keypad.weak: true`
only on 103 (it was called `focusEmphasis` in Phase A).

Open against API.md, raised to the design line: (a) the lock view's own field
names under `screen` - I use `brand`, `clock`, `pin { length, filled }`,
`message { text, tone }`, `keypad`; (b) whether `Keypad.size` is chosen by the
view (172x100 PIN pad, so no geometry in fixtures per S1) or passed from the
fixture; (c) A1's `focus: true` + `flag` shape vs S4's `Keypad.focus` key id -
I use the key id.

## 1. What the four frames draw

All four are the same lock screen; only the state differs:

| frame | pin dots filled | message (tone) | focus key | focus emphasis | pad |
| --- | --- | --- | --- | --- | --- |
| 100 | 0 of 4 | `Enter your 4-digit PIN` (info) | `1` | full | usable |
| 101 | 3 of 4 | `Enter your 4-digit PIN` (info) | `9` | full | usable |
| 102 | 0 of 4 | `That PIN was not right. Try again.` (error) | `1` | full | usable |
| 103 | 0 of 4 | `Too many tries. Try again in 0:25.` (error) | `1` | weak (45 %) | disabled |

Constant across the four: wallpaper + heavy lock veil, `STATION` wordmark, clock
`21:15` (dot colon), four PIN dots, the 3×4 keypad, and the caption strip
(`SPEC` pill · numbering · screen name · `<em>` sentence). No top bar.

## 2. Components and props/variants these frames need

### 2.1 Frame wrapper and the `lock` view (partly covered by stage 0)

- **Covered:** `Screen` already takes a variant string, so `variant: 'bare lock-bg'`
  renders `screen bare lock-bg`; `sheets.js` already carries `lock` → `lock.css`,
  and `Caption`/`Frame` already take `{ tag, num, name, note }`. My fixtures use
  those (`sheets: ['lock']`, caption keys renamed). No shared-CSS ask is left.
- **Still needed: a `lock` view** in `src/views/index.js` (only `rows` exists).
  Shape: `Frame` → `Screen variant` → `.lock-wrap` (full-height flex column, centred
  on both axes, `padding-bottom: 40px`) holding the header, PIN dots, message and
  the `Keypad` in `container="pin-pad"`.
- Inside `.screen.lock-bg` the veil is the `lock.css` override
  (`rgba(11,12,12, 0.90 / 0.93 / 0.96)`); `.screen.bare` padding stays.

### 2.2 `LockHeader` — brand + clock, no top bar (new; not one of the nine)

- `TopBar` does not fit: the lock screen has no tabs, no Search/Settings, no
  network status, and its clock is 62 px (Doto 700, `letter-spacing: 0.08em`),
  not the top bar's 26 px.
- Props: `brand` (`Station`, drawn uppercase — Doto 800, 34 px, `0.12em`;
  the frame's text is `Station` and the uppercase comes from CSS) and
  `time` (`21:15`, pinned like `TopBar`'s `clock`).
- `TopBar.jsx` already has the dotted-colon `Clock`, but it is private to that file.
  Re-raise: export that `Clock` (or move it to a shared atom) so `LockHeader` draws
  the same `.dcolon` markup instead of copying it; the only new markup is the
  brand span and the lock clock's class. One edit in a shared file, by its owner.

### 2.3 `PinDots` — the four-dot PIN row (new; not one of the nine)

- Props: `length` (4), `filled` (0–3). Optionally an accessible label
  ("PIN, 3 of 4 digits entered").
- Spec from `lock.css`: 34 px circles, `gap: 26px`, `margin-top: 46px`; hollow = 2 px
  `--ink-3` border; filled = `--ink` fill and border.
- The PIN row is shared with 112/113 (PIN set / confirm). Coordinate the API with
  the search/PIN-set batch so it is one component.

### 2.4 `LockMessage` — the line under the dots (new; not one of the nine)

- Props: `text`, `tone: 'info' | 'error'`. Info is `--ink-2`, error is
  `--status-err-ink` (`.lock-msg.err`). The tone is a token on the component, not
  a colour in the fixture, so the red `!` the design system wants on an error
  (`lock 102`, deferred to v0.3, R4 #19/#20 E) is **a one-file addition in
  `LockMessage` later** — no fixture edit, no frame edit.
- **Text only for now:** the current PNG shows no icon, and the port must not draw
  it; the tone stays so it can be added without touching data.
- Spec from `lock.css`: Instrument Sans 500, 28 px, `letter-spacing: -0.01em`,
  centred, `min-height: 36px`, `margin-top: 30px`.
- 110/112/113 use `.lock-hint` in the same slot (22 px, `--ink-3`, left aligned
  inside `.pin-page`). Those frames belong to the search/PIN-set batch; the API
  union should decide between one component with a variant and two small ones.

### 2.5 `Keypad` — the 3×4 numeric pad (named in the nine; variants these frames need)

`Keypad.jsx` in stage 0 already has `container: 'pin-pad'` with a flat `keys` list,
`FocusRing size="sm"` on the focused key and the `flag` pill. What it does **not**
express yet (checked against `Keypad.jsx` at `40d6fd9`): the `confirm` key class,
the `weak` class on the focused key, and the disabled (`pin-pad off`) container.

Built from `mock.css`'s `.key` chip, sized up by `lock.css`:

- **Keys**: 12 keys in visual row-major order — `1 2 3 / 4 5 6 / 7 8 9 / ⌫ 0 OK`.
  Each key: `id`, `label`, `kind: 'digit' | 'delete' | 'confirm'`.
- **Confirm key** (`kind: 'confirm'`): the only accent key on the pad — accent
  background, `--accent-ink` text, accent border. Intrinsic to the kind, and
  suppressed when the pad is disabled.
- **Focus**: `focus` (key id) + `weak: boolean`. Weak = the brackets at 45 %
  (mock.css's `.weak .bk`, used by 103 while the pad is disabled). The `Focus`
  flag stays at full strength in both states.
- **Disabled** (`disabled: true`, `lock.css`'s `.pin-pad.off`): every key label drops
  to `--ink-3`; the focused key and the confirm key drop to `--chip-bg`
  background, `--ink-3` text, `--border` border. Keys stay on screen (no reflow) and
  the focused key stays focusable and visibly focused — the only action is a no-op.
- **Focus brackets**: the small `.bk` (15 px arms, `−8px` offset), not `.bk-lg`.
- **Focus flag**: the `Focus` pill sits above the focused key
  (`top: −34px`, horizontally centred).
- **Size variant**: this pad is 172×100 keys with 34 px labels, grid
  `repeat(3, 172px)`, `gap: 18px`, `margin-top: 34px`; `mock.css`'s `.key` base is
  160×92 / 30 px. Either `Keypad` exposes a size variant, or the per-screen CSS
  keeps the `.pin-pad .key` override — please state which in the frozen API, since
  a per-screen CSS override only works if the page can still target the key class.
- **Delete glyph**: the frames render the delete key as the character `⌫` (U+232B)
  through the font fallback, **not** as an SVG icon. `lock.css` has a `.pin-pad .key .ico`
  rule ready for an icon, but no frame uses it and the reference PNG shows the
  glyph. Keep the character, or the PNG cannot match.
- **Shared with 112/113**: same pad inside `.pin-page` (left-aligned column,
  `.pin-page .pin-pad { margin-top: 30px }`). Coordinate the API with the
  search/PIN-set batch.
- **Interaction** (play/demo mode only, not needed for pixel parity): digit and
  delete = `move`, confirm = `ok`, disabled = no-op with `edge`
  (`design-system/MOTION-SOUND.md` §4). The static frames need none of it.

### 2.6 `FocusRing` / key focus — variants used here (named in the nine)

- `FocusRing size="sm"` already draws the small `.bk` (15 px arms). `Key` already
  renders the `flag` pill after it at the `top: −34px` centred position, and the
  flag stays full strength in both focus states.
- The weak state is CSS only: mock.css `.weak .bk { opacity: 0.45 }`. So the one
  missing bit is the `weak` class on the focused key when `keypad.weak` is true
  (103), which the pad's container can also apply (`pin-pad off`). No new
  `FocusRing` prop is needed if the frozen `Key` accepts it.

## 3. Explicitly not needed

No `TopBar`, `RowHead`, `Card`, `Poster`, `ListItem`, `Dialog` or `ProgressBar`
in these four frames. No icon on the message line, no hint line, no buttons
outside the pad.

## 4. Shared-layer asks after reading stage 0 (all resolved or re-raised)

1. **`lock.css` is already wired** — `src/sheets.js` carries `lock` and a fixture
   lists `sheets: ['lock']`, as the hand-written frames link it. No CSS edit asked.
2. **Pinned clock is already the idiom** — `TopBar` takes `clock` and only falls
   back to `useClock.js` when it is absent; `LockHeader` should do the same, so
   `clock: '21:15'` in the fixture is enough for the export.
3. **Caption** is `Caption.jsx` (`tag`, `num`, `name`, `note`); the fixtures carry
   the four strings verbatim.
4. **Re-raised, not mine to edit:** export `TopBar`'s private `Clock` (the
   `.dcolon` markup) for `LockHeader` to reuse (see 2.2); and the `lock` view name
   in `views/index.js` is the design line's call.

## 5. Stop-and-report items (no workarounds planned)

- Every value in 100–103 comes from `mock.css` / `lock.css` / `speed.css`; nothing
  in this batch needs a design-value change.
- If the frozen `Keypad` cannot express (a) a disabled pad whose focused key is
  still drawn with weak brackets and a full-strength `Focus` flag, or (b) the
  172×100 key size, I will stop and report rather than work around it in my frame
  files.
- If the frozen `Keypad` renders the delete key as an SVG icon instead of the
  `⌫` character, the PNG match will fail on that key's pixels; that is a
  stop-and-report for the design line, not a frame edit.

## 6. Port (pass 2) — files, registration, numbers

New files only, per API.md §9 (batch g owns `lock`):

- `src/views/LockView.jsx` — the `lock` view: `Frame` → `Screen variant` →
  `.lock-wrap` → `LockHeader`, `PinDots`, `LockMessage`, `Keypad`.
- `src/components/lock/LockHeader.jsx`, `DotClock.jsx`, `PinDots.jsx`,
  `LockMessage.jsx`, `Keypad.jsx` — the lock family's components.
- No new CSS (the frames already opt into `lock.css` through `sheets: ['lock']`,
  which `sheets.js` carries, and `mock.css` is the bundle sheet) and no icons
  (the delete key is the character U+232B from the fixture, as the PNG shows).
- No shared file was edited: `Card`, `RowHead`, `TopBar`, `Frame`, `Screen`,
  `Row`, `Dialog`, `Keypad`, `Poster`, `ProgressBar`, `FocusRing`, `Caption`,
  `ListItem`, `EntryCard`, `icons`, `views/index.js`, `registry.js`, `sheets.js`,
  `assets.js`, `mock.css`, `speed.css` are untouched.

**Registration for the stage-0 writer:** the view name is `lock` → `LockView`
(`src/views/LockView.jsx`). Until `views/index.js` globs `./*.jsx` (API.md §9
step 1) or lands `lock: LockView`, `?frame=100-lock-empty` reports that the view
is missing.

**Fixture focus shape.** The focused key carries `focus: { id: 'key:1', flag:
'Focus' }`, API.md §8 A1's shape (and what `01-home.js`/`Card.jsx` implement in
pass 1); A1 also gives `key:5` as the element-scoped id example and says there
is no standalone `flag` prop. (`keypad.weak: true` applies the 45 % brackets to
that focused key for 103, i.e. the frame's `key weak focus`.) If the union really
wants a boolean `focus: true` + `flag` on the key instead, it is a one-line change
in the four fixtures and the `Key` component.

**Numbers** (export run with the view registered locally to stand in for the
writer's registration, then reverted so no shared file is in this branch):

```
100-lock-empty  differing pixels 0 of 2073600, max channel delta 0
101-lock-typed  differing pixels 0 of 2073600, max channel delta 0
102-lock-wrong  differing pixels 0 of 2073600, max channel delta 0
103-lock-cooldown  differing pixels 0 of 2073600, max channel delta 0
```
