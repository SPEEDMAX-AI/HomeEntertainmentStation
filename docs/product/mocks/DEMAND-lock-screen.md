# Component demand — lock screen frames (batch g: 100–103)

Phase A deliverable. Frames: `100-lock-empty`, `101-lock-typed`, `102-lock-wrong`,
`103-lock-cooldown` (`docs/product/mocks/<frame>.html` + `.png`). Their CSS is
`lock.css` on top of `mock.css`. Data-only fixtures sit in
`docs/product/mocks/fixtures/<frame>.js`; the exact fixture format and file location
are re-cut to whatever API freeze publishes.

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

### 2.1 Frame wrapper — a `lock` screen variant (shared layer)

- `screen: 'lock'` means: no top bar, and the heavier veil from `lock.css`
  (`.screen.lock-bg` overrides `--mock-veil` to `rgba(11,12,12, 0.90 / 0.93 / 0.96)`);
  the existing `.screen.bare` padding (88 px top, 60 px bottom) stays.
- Inside it: `.lock-wrap` — a full-height flex column, centred on both axes,
  `padding-bottom: 40px`.
- Request: the wrapper accepts the screen variant so the lock veil can apply, and
  the caption comes from the fixture (`pill`, `num`, `screenName`, `note`).

### 2.2 `LockHeader` — brand + clock, no top bar (new; not one of the nine)

- `TopBar` does not fit: the lock screen has no tabs, no Search/Settings, no
  network status, and its clock is 62 px (Doto 700, `letter-spacing: 0.08em`),
  not the top bar's 26 px.
- Props: `brand` (`Station`, drawn uppercase — Doto 800, 34 px, `0.12em`;
  the frame's text is `Station` and the uppercase comes from CSS) and
  `time` (`21:15`).
- The wordmark spec is identical to the top bar's `.wm`; the clock's **dotted
  colon** (`.dcolon`) is the same mark the top bar clock uses. Request: one shared
  `DotClock` / `DotTime` atom used by both `TopBar` and `LockHeader`, so the colon
  markup lives in one place and the two timestamps cannot drift.
- The time must come from the fixture (pinned `21:15`), not from a live clock
  (see §4).

### 2.3 `PinDots` — the four-dot PIN row (new; not one of the nine)

- Props: `length` (4), `filled` (0–3). Optionally an accessible label
  ("PIN, 3 of 4 digits entered").
- Spec from `lock.css`: 34 px circles, `gap: 26px`, `margin-top: 46px`; hollow = 2 px
  `--ink-3` border; filled = `--ink` fill and border.
- The PIN row is shared with 112/113 (PIN set / confirm). Coordinate the API with
  the search/PIN-set batch so it is one component.

### 2.4 `LockMessage` — the line under the dots (new; not one of the nine)

- Props: `text`, `tone: 'info' | 'error'`. Info is `--ink-2`, error is
  `--status-err-ink` (`.lock-msg.err`).
- Spec from `lock.css`: Instrument Sans 500, 28 px, `letter-spacing: -0.01em`,
  centred, `min-height: 36px`, `margin-top: 30px`.
- **Text only, no icon.** The design system's "error carries an icon and text"
  rule is not what these frames draw; the missing red `!` on lock 102 is the
  deferred v0.3 item (R4 #19/#20, item E) and must not be added in this port.
- 110/112/113 use `.lock-hint` in the same slot (22 px, `--ink-3`, left aligned
  inside `.pin-page`). Those frames belong to the search/PIN-set batch; the API
  union should decide between one component with a variant and two small ones.

### 2.5 `Keypad` — the 3×4 numeric pad (named in the nine; variants these frames need)

Built from `mock.css`'s `.key` chip, sized up by `lock.css`:

- **Keys**: 12 keys in visual row-major order — `1 2 3 / 4 5 6 / 7 8 9 / ⌫ 0 OK`.
  Each key: `id`, `label`, `kind: 'digit' | 'delete' | 'confirm'`.
- **Confirm key** (`kind: 'confirm'`): the only accent key on the pad — accent
  background, `--accent-ink` text, accent border. Intrinsic to the kind, and
  suppressed when the pad is disabled.
- **Focus**: `focus` (key id) + `focusEmphasis: 'full' | 'weak'`. Weak = the
  brackets at 45 % (mock.css's `.weak .bk`, used by 103 while the pad is disabled).
  The `Focus` flag stays at full strength in both states.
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

### 2.6 `FocusRing` — variants used here (named in the nine)

- Small bracket (`size: 'sm'`, `.bk`), `weak` (opacity 0.45), flag placed
  `above` the element (`top: −34px`, centred) with the text `Focus`. Confirm the
  frozen API covers small + weak + above-flag on one element.

## 3. Explicitly not needed

No `TopBar`, `RowHead`, `Card`, `Poster`, `ListItem`, `Dialog` or `ProgressBar`
in these four frames. No icon on the message line, no hint line, no buttons
outside the pad.

## 4. Shared CSS / tooling asks (not mine to edit — one writer takes them)

1. **`lock.css` is shared** between 100–103 and 12a/110/112/113 (another batch). I
   did not edit it. The frozen layer needs to carry it (or its rules) once so the
   lock class names exist in the ported app; the same applies to `mock.css`'s
   `.key` rules.
2. **Frozen clock for export**: all four frames pin the clock at `21:15`. If the
   ported app uses the live-clock idiom from `apps/web-launcher-mock/src/hooks/useClock.js`,
   the scripted export must take the fixture's time instead of `new Date()`.
3. **Caption strip** (`SPEC` pill, numbering, screen name, `<em>` sentence) is
   wrapper-owned; the fixtures carry the exact strings verbatim.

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
