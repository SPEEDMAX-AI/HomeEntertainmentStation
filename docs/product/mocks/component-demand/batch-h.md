# Component demand list — batch h

Frames: `11-search`, `11-search-keyboard`, `110-lock-settings`, `112-pin-set`.
Baseline: `origin/dev` = `3b6ddc4` (branch `design/mocks-react/h`). Source of truth for every
number below is the frame HTML plus `mock.css` / `lock.css` / `speed.css` on that baseline.

Data-only fixtures written in Phase A (JSON, one per frame, strings copied verbatim):

- `docs/product/mocks/fixtures/batch-h/11-search.json`
- `docs/product/mocks/fixtures/batch-h/11-search-keyboard.json`
- `docs/product/mocks/fixtures/batch-h/110-lock-settings.json`
- `docs/product/mocks/fixtures/batch-h/112-pin-set.json`

Checked: all 93 caption / label / sub / hint / note strings resolve verbatim in the frame HTML
(the clock is the one exception — see *Questions* below).

## 1. Components my four frames need

| Component | Frames | Variant / shape used here |
| --- | --- | --- |
| Frame wrapper | all 4 | caption strip (`SPEC` pill · `.num` · screen name · `<em>` sentence), `1920×1080`, screen class `search` (11×2), `bare` (110, 112), `bare pin-page` (112) |
| `TopBar` | 11-search, 11-search-keyboard | brand (logo + `Station` wordmark, no divider), two named entries `Search` (active, accent dot under) and `Settings`, network `Online`, clock `21:15` |
| `RowHead` | 11-search | `Results` + count `2` |
| `Card` | 11-search | search size, kind line (`Movie` / `Game`), large focus bracket on the tile + `Focus` pill |
| `Poster` | 11-search | plain cover art, no progress, no badge |
| `FocusRing` | all 4 | two sizes + three pill placements (table in §2) |
| `ListItem` | 110-lock-settings | settings row (`set-row`): icon + label + sub + trailing control (switch **or** `›`) |
| `Keypad` | 112-pin-set | 3×4 numeric pad, dots + message + hint, accent `OK` key, focused key |
| **QWERTY keyboard** | 11-search-keyboard | **not among the nine** — see §3.1 |
| **Switch** (and its focus wrap) | 110-lock-settings | **not among the nine** — see §3.2 |
| **Query box** (search field) | 11-search, 11-search-keyboard | **not among the nine** — see §3.3 |
| **Page header** (crumbs + page title) | 110-lock-settings, 112-pin-set | **not among the nine** — see §3.4 |
| **Hint line** | 110-lock-settings, 112-pin-set | **not among the nine** — see §3.5 |
| **Icon set** | 11×2, 110 | four glyphs, exact path data in §3.6 |

`Dialog` and `ProgressBar` are **not** used by this batch.

## 2. Per-component demand

### FocusRing — the pill placement is not uniform

Two bracket sizes and three pill positions appear in my frames. The brackets stay a component;
the `Focus` pill offset differs per host and is currently CSS (`mock.css` / `speed.css`), so it
either becomes a `placement` prop on `FocusRing` or the host component owns it. Either way it
must not be re-typed per frame.

| Host | Brackets | `Focus` pill |
| --- | --- | --- |
| `Card` (search result, `.card.focus > .tile`) | `bk-lg` (32 px arms, grain 8, dot 2.2, inset 12) on `.tile` only — title and kind stay outside | inside the tile, `top: 10px; left: 10px` |
| key on the QWERTY keyboard and on the PIN pad (`.key.focus`) | `bk` (15 px arms, grain 5, dot 1.5, inset 8) on the key box | above the key: `top: -34px; left: 50%; translateX(-50%)` |
| switch (`.switch-wrap.focus`) | `bk` on the switch box (the wrap is `inline-flex`, so it is exactly the 66×36 switch) | left of the switch: `right: 100%; top: 50%; translateY(-50%); margin-right: 18px` |

The switch case is a third placement — please do not assume pill-inside-tile is the only one.
`focusFlag` is data on the focused node (`"Focus"` in all four of my frames; the text stays the
frame's job to supply, since other batches use `Focus · OK plays` etc.).

### TopBar

Data: `brand { logo, wordmark }`, `entries [{ id, icon, label, active? }]`, `network { state, label }`, `clock`.

- brand: `logo` = `logo_avatar.png`, 44×44 round; wordmark `Station` in Doto 800, 34 px, `.12em`, uppercase; `.tv-brand.plain` drops the right divider/padding/margin (my frames have no plugin tab).
- entries: icon 18 px inside the 40×40 `.tv-ic` chip (`--ink-2`), label 20 px / 450 / `--ink-2`, 12 px gap, 26 px between the two entries. Active entry (`Search` here): icon **and** label go `--ink` and an accent dot (5×5, `--accent`) sits under the entry at `left: 50%; bottom: -12px`.
- network: 8×8 `--status-ok` dot + 10 px gap + `Online` (20 px / `--ink-2`). My frames only need the online form; `offline` is the same shape with `--status-err-ink` + `Offline`.
- clock: Doto 26 px, `.06em`, `--ink`, with the two-dot colon (`dcolon`); the text-shadow list for the bar (`0 1px 12px rgba(0,0,0,.6)`) covers brand wordmark, clock and all three labels.
- No top-bar focus mark in any of my frames (the active Search entry is state, not focus).

### RowHead

`title: 'Results'`, `meta: '2'`. 16 px baseline gap, meta 20 px `--ink-3`.

**Baseline note**: on `origin/dev` the row head is still `.row h2` in Doto 700 / 26 px / `0.08em` / uppercase (`dot-txt` on the label). The P0-5 change (Instrument Sans 500, 28 px, sentence case) lives on `design/screens-2` and is **not** in this branch's baseline or PNGs. Please keep whichever the integrated baseline carries; I did not change a type value.

### Card / Poster (search results)

`.screen.search` overrides: card `width: 460px`, art `height: 258px`, title `30px`. `.scroller` is the shared one (`gap: 40px; padding: 22px 10px 28px`), so the focused tile's large bracket clears the row's left edge.

- Fields: `title`, `kind` (`Movie` / `Game`), `image`, `focus`, `focusFlag`. `.kind` = 18 px / 450 / `--ink-3`, margin-top 6, shared card shadow. Title is 23 px in base CSS, 30 px under `.screen.search`, margin-top 12, `letter-spacing: -0.015em`, one-line ellipsis.
- No progress bar, no state badge, no sub line, no weak focus, no dense variant in these cards.
- `.query-box + .row { margin-top: 30px }` — the row sits 30 px under the query box.

### ListItem — settings row (`set-row`)

Fields per row: `icon`, `label`, `sub`, `control`.

- box: `min-height: 104px`, `margin-top: 14px`, `padding: 0 28px`, `gap: 22px`, `background: --surface`, `border: 1px --border`, `radius: 14px`, label `--font-title` 500 28 px `--ink`.
- `row-ico`: 30×30, `--ink-3`, `stroke-width: 1.8`, round caps/joins.
- `sub`: margin-top 4, **serif** (`--font-serif`) 20 px `--ink-2`, `min-height: 0`, no text-shadow.
- `control.type: 'chevron'` → `.go`: `margin-left: auto`, `--font-label` 24 px `--ink-3`, glyph `›`.
- `control.type: 'switch'` → `.switch-wrap` (`margin-left: auto; display: inline-flex`), see §3.2.
- Row-level focus (`.set-row .flag` at `right: 96px`) is **not** used by 110: my frame focuses the switch, not the row. (13-plugins exercises the row case.)

### Keypad (PIN pad, 112)

Data: `dots { count, filled }`, `message`, `keys`, `hint`.

- `.lock-dots`: 26 px gap, 34×34 dots, 2 px `--ink-3` ring, filled = `--ink` fill + border. In `pin-page` the column starts at the top (`margin-top: 0` on the dots).
- `.lock-msg`: margin-top 30, `min-height: 36px`, `--font-title` 500 28 px, `-0.01em`, `--ink-2`, **left-aligned** on the PIN pages, centred on the lock screen (`103`'s `.err` red variant exists in `lock.css` for another batch).
- `.pin-pad`: `grid-template-columns: repeat(3, 172px)`, `gap: 18px`, `margin-top: 34px` on the lock screen and **30 px** under `.screen.pin-page`; keys 172×100, `font-size: 34px`.
- key variants: default (`--chip-bg`, 1 px `--border`, `--ink`), `focus` (`.key.focus`: `--pill-active` fill and border, `--pill-active-ink` text — an inverted beige key, not just a ring), `confirm` (`OK`: `--accent` fill/border, `--accent-ink`). A dimmed pad variant (`.pin-pad.off`) exists in `lock.css` for `103`; my frame does not use it, but it is the same component.
- keys in 112 are plain text labels: `1`–`9`, `⌫`, `0`, `OK` — no icons.

### Frame wrapper (what my frames alone ask of it)

Render the caption verbatim: `SPEC` pill + `.num` + screen name + `<em>` sentence, 54 px strip at the bottom edge, opaque `--bg`, `--panel-border` top rule, 20 px label, 22 px ink for num/screen name. Screen variants: default (with top bar, `padding: 148px 88px 60px`), `bare` (`padding-top: 88px`), plus the `pin-page` column left-alignment (`.pin-page .lock-wrap` becomes top/left aligned, `height: auto`, `padding-top: 24px`, text-align left).

## 3. What the nine named components do not cover

### 3.1 QWERTY on-screen keyboard (11-search-keyboard) — the big one

Not a `Keypad` variant: it is a four-row alphabet grid with per-row offsets and four wide keys.

- `.kb`: `margin-top: 30px`, **`width: 1708px`**, `display: flex; flex-direction: column; gap: 14px`; `.kb-row`: `display: flex; gap: 12px`; offsets: row 2 `padding-left: 86px`, row 3 `padding-left: 162px`, rows 1 and 4 none.
- `.key`: `160×92`, `radius: var(--r-btn)`, `background: var(--chip-bg)`, `border: 1px solid var(--border)`, `--font-title` 500 30 px `--ink`; focus = inverted beige (`--pill-active` / `--pill-active-ink`).
- wide keys (my fixture carries them as numeric `width`): space **828**, `⌫` and `123` **180**, `Clear` / `Done` **200**, `.` and `-` **120**. (In `mock.css` these are `.key.w2/w3/w4/w5` and the widths do not increase monotonically — please keep the numbers, not the class-letter order.)
- rows and labels: `Q W E R T Y U I O P` · `A S D F G H J K L` · `Z X C V B N M ⌫` · `123 space . - Clear Done`.
- focus is on `Q` with the `Focus` pill above it (§2 table).

Suggested API (writer's call): a `KeyGrid` primitive shared with `Keypad` — `rows: [{ offset?, keys: [{ label, width?, focus?, variant? }] }]` — so both keyboards draw the same `.key` box, or a dedicated `AlphaKeyboard` if the shared layer prefers a fixed layout.

### 3.2 Switch (+ focus wrap)

`.switch` lives in `speed.css`: `--r-pill`, `--track-bg`, 1 px `--border-strong`, 2 px padding, knob `--ink-2`; `.on`: `--accent` fill/border, knob `--accent-ink`, knob right-aligned. Under `.set-row`: **66×36** with a **24×24** knob (`mock.css` overrides the 44×24 / 18 px base). Focus is on the wrap (`bk` + pill to the left, §2). Needs `on: boolean` and `focus` state.

### 3.3 Query box (`query-box`)

`display: flex; align-items: center; gap: 18px`, **900×92**, `padding: 0 26px`, `background: var(--input-bg)`, `border: 1px solid var(--border-strong)`, `border-radius: var(--r-input)`, text 40 px serif `--ink`. Search glyph 32×32 `--ink-3` on the left. `caret: false` in `11-search`, `caret: true` in `11-search-keyboard` — the caret is `speed.css`'s `.caret` (3×42 here, `--accent`, `margin-left: 2px`, inline-block). The box is never focused in my frames.

### 3.4 Page header (crumbs + page title)

Both v0.2 frames open with `.caps` (`Menu › Settings › Lock screen`, 20 px `--font-label` 450 `--ink-3`) over `.page-title` (`--font-title` 500 52 px, `-0.03em`, `--ink`, `margin: 8px 0 6px`). Note `.pin-page-title` in `112` is an exact duplicate of `.page-title` — it carries no extra value and can go.

### 3.5 Hint line

Two shapes, same voice: screen hint on 110 (`.hint`, `margin-top: 12px`, `max-width: 1080px`, 22 px, `--ink-2`, `line-height: 1.45`) and the in-column hint on 112 (`.lock-hint`, `margin-top: 34px`, `max-width: 900px`, 22 px, `--ink-3`, centred on the lock screen / left on `.pin-page`). A `Hint` primitive with `align` + width variant, or ownership by the host component — writer's call.

### 3.6 Icon set

My frames draw four inline SVGs (all `viewBox="0 0 24 24"`, `fill="none"`, `stroke="currentColor"`, `stroke-width="1.8"`):

- `search`: `<circle cx="11" cy="11" r="7"/><path d="M20 20l-3.5-3.5"/>` — top bar (18×18, `round` caps/joins on the query-box copy) and the query box (32×32 via `.ico`).
- `settings`: `<circle cx="12" cy="12" r="3.2"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/>` — top bar Settings entry.
- `lock`: `<rect x="4.5" y="10.5" width="15" height="9.5" rx="2"/><path d="M8 10.5V8a4 4 0 0 1 8 0v2.5"/>` — 110 row 1.
- `lock-keyhole`: `<path d="M12 4.5a3.5 3.5 0 0 0-3.5 3.5v1H7.5v11h9v-11h-1V8A3.5 3.5 0 0 0 12 4.5Z"/><circle cx="12" cy="14" r="1.4"/>` — 110 row 2.

My fixtures reference icons by these four names. The top-bar glyphs sit in a 40×40 chip (18×18 glyph); the row glyphs are 30×30 `--ink-3`.

## 4. Fixture notes and conventions

- Files are **JSON**, one object per frame: `frame`, `caption { pill, num, screenName, note }`, then the frame's own data. Pure data — no markup, no components, no imports.
- Asset paths are **repo-root relative** (`apps/web-launcher-mock/public/artwork/the-last-of-us.jpg`, `apps/web-launcher-mock/design-system/assets/logo_avatar.png`), the same files the frame HTML points at through `../../../`.
- `topBar` is identical in the two `11-*` fixtures (same clock, same entries). If the frozen fixture format has shared fragments, hoist it then; I kept each fixture self-contained for a deterministic export.
- Focus is a boolean `focus` next to the focused node (`card`, `key`, `control`), plus `focusFlag` text. There is no separate `row.focus` index to keep in sync.
- Key widths / row offsets are the `mock.css` numbers as data; if the writer prefers, the QWERTY layout may hardcode them and the fixture may drop `offset`/`width`. Phase B adapts to whatever the published format is.
- `screen.column: "left"` on 112 is the `pin-page` modifier (`.pin-page .lock-wrap`), not a design change.
- The frame HTML `<title>` strings (`12.0 · 11 Search`, `Search — keyboard`, `v0.2 · 110 Lock screen settings`, `v0.2 · 112 Set a PIN`) are not in the fixtures; if the frozen format carries a document title (the gallery reads it), add it then.

## 5. Per-frame component matrix

| Component | 11-search | 11-search-keyboard | 110-lock-settings | 112-pin-set |
| --- | --- | --- | --- | --- |
| Frame wrapper (`search`) | ✓ | ✓ | | |
| Frame wrapper (`bare`) | | | ✓ | ✓ (+ `pin-page`) |
| TopBar | ✓ | ✓ | | |
| Query box | ✓ (no caret) | ✓ (caret) | | |
| RowHead | ✓ | | | |
| Card / Poster | ✓ ×2 | | | |
| FocusRing | ✓ `bk-lg` + pill in tile | ✓ `bk` + pill above key | ✓ `bk` + pill left of switch | ✓ `bk` + pill above key |
| QWERTY keyboard | | ✓ | | |
| Page header | | | ✓ | ✓ |
| ListItem (`set-row`) | | | ✓ ×2 | |
| Switch | | | ✓ | |
| Keypad (dots / message / pad / hint) | | | | ✓ |
| Hint line | | | ✓ | ✓ |
| Icons | search, settings | search, settings | lock, lock-keyhole | — |

## 6. Questions / risks for the design line

1. **Clock colon.** The top-bar clock is not the string `21:15` in the HTML: it is `21<span class="dcolon"><i></i><i></i></span>15`. My fixture stores `clock: "21:15"` and expects `TopBar` to draw the dot-matrix colon (Doto has no clean colon). If the frozen API wants `{ hour, minute }`, that is a one-line fixture change.
2. **Wallpaper / logo URLs.** `mock.css` pulls the wallpaper with a relative `url()` resolved from the stylesheet's own location, and the frames point at `../../../apps/web-launcher-mock/...`. If the React app serves CSS from a different directory, both break silently and every frame's pixel diff moves. Stage 0 should own those URLs; I did not touch them.
3. **Row-head type rule.** `origin/dev` still has Doto row heads; `design/screens-2` has the P0-5 Instrument Sans version and re-shot 27 PNGs. My branch follows `origin/dev` and its PNGs. Whichever lands in the integrated baseline, `RowHead` should read the rule from CSS, not bake a font-size.
4. Nothing in these four frames needs a design value changed to be reproduced. No blocking gaps: the only thing missing from the nine named components is the list in §3, and none of it requires new colours, sizes or spacing — all of it already exists in `mock.css` / `lock.css` / `speed.css`.

## 7. Phase A status

Changed: four fixtures under `docs/product/mocks/fixtures/batch-h/` + this demand list. No component code, no CSS, no frame HTML, nothing outside `docs/product/mocks/**`.
Verified: fixtures parse as JSON; every caption / label / sub / hint / note string was checked against its frame HTML (93 of 93, excluding the clock's `dcolon`).
Not yet verified: everything pixel-related — Phase B waits for the frozen API, fixture format, export/diff commands and the stage-0 sha.
