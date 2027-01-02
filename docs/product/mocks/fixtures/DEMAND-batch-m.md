# Component demand list — batch m (frames 52, 53, 60, 61)

Phase A. Fixtures in this directory (`52-live-error.js`, `53-live-playing.js`,
`60-retro-row.js`, `61-retro-blocked.js`) are data only: every frame value is
transcribed from the frame HTML and checked verbatim against it (caption, dialog
copy, card titles, badges, progress widths, row heads, art paths). No markup and no
components are proposed here — this is what the frames need from the frozen layer.

Paths follow the convention the design line fixed for all 14 batches: fixtures sit flat
at `docs/product/mocks/fixtures/<frame>.js` (the file name is the frame id, because
`play-frames.js` and the export look a frame up by id), one demand doc per batch at
`docs/product/mocks/fixtures/DEMAND-<batch>.md`. The fixture *shape* is still mine until
the freeze publishes it.

## 1. Fixture shape I used (will adapt to the published one)

Per frame, one default export:

```
{ id, caption: { pill, num, screen, sentence }, topBar | null, focused,
  rows: [ { id, kind, title, meta, specTag?, items: [...] } ],
  dialog | null, live | null }
```

- `caption` is the review annotation under the frame. `pill` = the `SPEC` pill,
  `num` = numbering, `screen` = screen name, `sentence` = the `<em>` sentence. All four
  verbatim, including the straight vs curly apostrophes (`Retro row` sentence has a
  straight `'`, `61` and `60` card titles have `’`).
- `kind` on a row: `live` | `media` | `retro`. On an item: `live` | `media` | `game`
  (the game item mirrors `HomeRow.kind = RETRO` + `ItemRef.kind = game`).
- Everything the shell must not invent is an explicit value: `transport: null` on the
  live screen (no seek / pause), `reason: 'missing-core' | 'missing-bios'` beside the
  short badge word, `dismiss: 'back'` on both dialogs.
- Copy keeps the mock's own wording, including the counts baked into 52's body
  (`1,026 channels`) — the shell does not locale-format them.
- Asset paths follow `apps/web-launcher-mock/src/data/launcher.js`
  (`/artwork/...`, `/wallpapers/...`), plus `design-system/assets/logo_avatar.png`
  for the top bar; see §4.7.

## 2. What the nine frozen components need for these frames

### Frame wrapper
- Page form (`60`, and behind the dialogs on `52` / `61`): 1920×1080, wallpaper
  (`--frame-wallpaper`) under `--mock-veil`, `padding: 148px 88px 60px`.
- Fullscreen-picture form (`53`): no padding, no veil, a stage image
  (`inset: 0`, `object-fit: cover`).
- Caption strip, verbatim: absolute bottom, 54px, opaque `--bg` with
  `border-top: 1px solid var(--panel-border)`, padding 0 24, gap 14, label font 20/450
  `--ink-2`, nowrap ellipsis on the sentence. Pill 14/500, `--pill-active` on
  `--pill-active-ink`, radius 4, padding 3×8, letter-spacing .04em. `num` and
  `screen` 22/500 `--ink`.

### TopBar (`52`, `60`, `61`; `53` passes `topBar: null`)
- brand: logo avatar + `Station` wordmark in Doto 34px/800, letter-spacing .12em,
  uppercase, no right divider (`.plain`).
- two entries, icon 18px + label (Search, Settings), 20/450 `--ink-2`, gap 12.
- network: 8px dot `--status-ok` + `Online`.
- clock `21:15`: Doto 26px, `tabular-nums`, colon drawn as **two dots**
  (`speed.css .dcolon`), not a text colon.
- text shadow `0 1px 12px rgba(0,0,0,.6)` on wordmark, labels, clock.

### RowHead
- title in Instrument Sans 500, 28px, sentence case (`--font-title`, letter-spacing
  −.015em, line-height 1.2) — visual review P0-5, commit `c65c88a`. The data carries
  the sentence-case label (`Continue watching`); the frame's `dot-txt` class stays in
  the markup but `.row h2` wins, so the head is **not** Doto. `origin/dev` as of
  `3b6ddc4` still has the superseded uppercase Doto rule — see §4.1.
- `meta` 20/450 `--ink-2` (same commit; `origin/dev` still has `--ink-3`).
- optional `specTag` review pill, `position: static` inside the heading row, sits in
  the flow (60's `Games, not emulators · reason said at cataloguing`).

### Card — three variants this batch uses
1. **media** (`60` row 1): 300×156 art, radius `--r-card`, cover image, progress bar
   (left/right/bottom 14, height 6, radius 99, `--track-bg` + `--accent`), title
   margin-top 12, 23px/500. Values: 32 / 68 / 61 / 15.
2. **live / channel** (`52` behind): the art box is **not** a poster — 1px
   `--border` box, centred stroked TV icon 62×62 `--ink`, channel number top-left at
   16/12 in 22/450 `--ink-2`, sub line = `now.title` at 21px, progress bar
   (55 / 30 / 8 / 72). Needs `art: icon + optional corner number`.
3. **game / retro** (`60`, `61`): image art + title; blocked state (§3.2) dims the art
   to `saturate(.45) brightness(.7)` and the title to `--ink-2`.
- Art box height is 156 for all three; titles are one line, ellipsis.

### FocusRing
- Small brackets only in this batch (`.bk`, 15×15 arms built from 15×5 and 5×15,
  offset −8px). Never `.bk-lg`.
- **weak** variant: bracket arms at `opacity: .45` — "reachable, cannot start"
  (`60` Night Racer). So weak is a FocusRing variant, not a card state.
- flag pill text from data: `Focus`, `Focus · OK says why`; 15/500, padding 3×8,
  radius 4, `--pill-active` / `--pill-active-ink`.
- **flag placement is per host** and must be a prop, not per-frame CSS:
  - card, top 10 / left 10;
  - retro card carrying a reason badge: top **52** / left 10 (pushed below the badge);
  - dialog button: outside the right edge, vertically centred, margin-left 22.
- brackets wrap the tile, so the card title stays outside them; on a button they wrap
  the button.

### Dialog (`52`, `61`)
- panel `.dialog.t-panel`: width 1040, padding 52×60, absolute left 50% / top 46%,
  translate(−50%,−50%), radius `--r-panel` 18, `--panel` + 1px `--panel-border` +
  20px backdrop blur.
- row: flex, gap 40, align-items flex-start; optional cover 172×248, radius
  `--r-card`, `object-fit: cover` (`61` uses the game's own art, `52` has no cover).
- body column max-width: **980** on 52, **1040** on 61. Either a prop or derived from
  cover presence — your call, but it is a real difference.
- title 54px/500 title font, letter-spacing −.03em, flex + gap 20 with a 46×46 leading
  icon; icon colour `--status-err-ink`; the glyph is a circled `!` (error is never
  colour-only).
- body 32px `--ink-2`, line-height 1.35, margin-top 16.
- exactly one action on both frames: `.btn.btn-primary.hit` — `--accent` background,
  `--accent-ink` ink, 1px `rgba(255,255,255,.12)` border, height 78, padding 0 34,
  30px/500, margin-top 30, brackets + flag outside right.
- the only other way out is the remote's Back key: **no close button, no Cancel row**.
  Dialog should not add one.

### ProgressBar
- used inside the art box (see Card); value is 0–100 straight from the mock's inline
  width. Frames here: 55/30/8/72 and 32/68/61/15.

Not used by batch m: `Poster`, `ListItem`, `Keypad`.

## 3. Gaps — what the nine named components do not cover

### 3.1 Live playback chrome (`53`) — not covered
The screen has no rows, no cards, no top bar: it is a fullscreen picture, a shade, an
on-air block and a now/next strip. Requesting one component (name it yourself;
I call it `LivePlayer`) taking `{ picture, onAir: { badge, channel: { number, name } },
now: { title, time }, next: { label, title, at } }`:

- **shade** over the picture, `inset: 0`:
  `linear-gradient(180deg, color-mix(in srgb, var(--bg) 58%, transparent) 0%, transparent 24%, transparent 60%, color-mix(in srgb, var(--bg) 84%, transparent) 100%)`.
  It is deliberately *not* the flat `--mock-veil` (it follows the still), so it must
  live in the shared layer or every picture frame reinvents it.
- **on-air block**: left 88, top 64, flex, gap 18.
  - `Live` pill: `--accent` background, `--accent-ink`, 20/500, letter-spacing .08em,
    uppercase, padding 6×14, radius 999, 8px dot in `--accent-ink`, gap 10.
  - channel line: 34/500 title font, `--ink`, shadow `0 1px 14px rgba(0,0,0,.6)`;
    the number is `--ink-2` with 12px after it.
- **strip**: left 88, right 88, bottom 88, flex, align-items flex-end,
  justify space-between, gap 40.
  - left: now title 40/500, letter-spacing −.02em, `--ink`, shadow
    `0 1px 16px rgba(0,0,0,.65)`; time line 24px `--ink-2`, margin-top 8, shadow
    `0 1px 12px rgba(0,0,0,.6)`.
  - right (right-aligned): eyebrow `Next` 18/450 uppercase, letter-spacing .06em,
    `--ink-3`; next title 28/500 `--ink-2`, margin-top 6, shadow
    `0 1px 12px rgba(0,0,0,.6)`; start time 20px `--ink-3`, margin-top 4.
- must render **no** transport: no seek bar, no pause, no subtitle/audio pills.

### 3.2 Card state badge (`.state`) — one shared shape, variants by wording
- Pill inside the art, top 12 / left 12, padding 6×12, radius 8, `--panel` background,
  1px `--panel-border`, 20px backdrop blur, 18/450 `--ink`, nowrap.
- Wording comes from the hub reason: `Missing core`, `Missing BIOS` here; frame 04 uses
  the same pill for `Not installed` / `Downloading 42%`, frame 92 for its
  cannot-preview reason. One component, text from data — not a per-frame pill.
- Its presence changes the card's focus-flag offset (top 52) — see FocusRing above.
- Blocked-card dim is a **second** filter, not `inert`: retro uses
  `saturate(.45) brightness(.7)`, `inert` uses `grayscale(1) brightness(.45)`,
  `loading` uses `saturate(.3) brightness(.55)`. The Card needs the state to pick the
  filter; batch m uses the retro one only.

### 3.3 Dimmed backdrop behind a dialog — not covered
- On `52` and `61` the whole page behind the dialog — wallpaper included — is
  `filter: brightness(0.42)`. It is a filter on the page subtree, not a scrim overlay,
  and the dialog sits outside the filtered subtree (its own panel is not dimmed). If
  the Frame wrapper owns the wallpaper it needs a `dim` mode (or the Dialog needs a
  backdrop wrapper around the page slot); per-frame CSS will not do.
- The panel is the `t-panel` primitive (§2, Dialog) — if the frozen `Dialog` is a
  generic panel, I need the 1040 / 52×60 / left-50%-top-46% geometry from it.

### 3.4 Channel-card art (icon instead of a poster) — cross-batch
Not a batch-m-only need: `52` (channels), `40` (smart-home tiles) and `80/81` (input
sources) all put a stroked icon in the art box, sometimes with a corner value. Request
`Card` accept `art: 'image' | 'icon'` + an `icon` key + optional corner `number`, so
those batches share one art-box rule instead of three.

### 3.5 Icon set
The frames draw inline SVGs (top-bar Search and Settings gear, the channel TV, the
dialog's circled `!`, at 18 / 46 / 62 px). The house idiom in
`apps/web-launcher-mock/src` is `lucide-react` with the glyph named in the fixture.
Fixtures here pass keys only (`search`, `settings`, `tv`, error `!`), so the frozen
layer owns the glyphs and their sizes. Please state which keys exist.

### 3.6 Top-bar data is identical on every home frame
I carry three copies (`53` passes `null`). Hoisting one shared chrome fixture into the
frozen layer — or defaulting `topBar` — would remove that from all 14 batches.

### 3.7 Asset roots
Fixtures reference `/artwork/*.jpg`, `/wallpapers/*.jpg` (the launcher.js idiom) and
`design-system/assets/logo_avatar.png`. The new app has to resolve those: either serve
`apps/web-launcher-mock/public` + `design-system/` from the dev server, or copy them at
build time. I do not copy binaries into `docs/**` myself.

## 4. Assumptions to confirm at the freeze
1. **Row-head type — ruled by the design line, but the base does not match yet.** The
   ruling: row heads are Instrument Sans 500 / 28px / sentence case and `.meta` is
   `--ink-2` (visual review P0-5, commit `c65c88a`), reference PNGs are the ones that
   commit re-rendered, port against that and diff to 0.
   What `origin/dev` (`3b6ddc4`) actually carries today: `mock.css` still has the
   uppercase Doto rule (26px/700, `'ROND' 20`, `text-transform: uppercase`) and
   `.meta { color: var(--ink-3) }`, and the PNGs for 52/60/61 are the **pre-`c65c88a`**
   blobs (`git rev-parse origin/dev:docs/product/mocks/60-retro-row.png` ≠ the same path
   on `design/screens-2`). `c65c88a` exists only on `origin/design/screens-2`; my four
   frames' HTML, `live.css` and `v02.css` are identical on both branches, so the only
   differences are that one CSS hunk plus the 27 re-rendered PNGs.
   Nothing to change in the port either way — the CSS and the reference PNG just have to
   come from the same commit. My four frames are base-agnostic: once `c65c88a` (or an
equivalent) is on the base I port from, the row head is what the frozen `RowHead`
   renders and both targets agree. Flagging it because every home-frame batch that
   ports against `origin/dev` as of `3b6ddc4` gets the old CSS with the old PNGs.
2. Fonts: the four `@font-face` faces ship with the frozen layer (imported from
   `apps/web-launcher-mock/design-system/speed.css`, not copied). Row heads are
   Instrument Sans; the Doto `ROND` axis is still needed for the wordmark, the clock
   and the top-bar type.
3. `row-head .spec-tag` and the caption strip are review annotation, not UI — they
   must still be drawn verbatim for the pixel diff (nothing in my frames hides them).
4. Live card number comes from `live.number` and may be absent (frame `50` has a
   channel without one); batch m always has one.

