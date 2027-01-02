# Component demand list — batch b (R5 #1, Phase A)

Frames: `05-playback`, `05-return`, `06-unsupported`, `15-quick-menu`.
Branch: `design/mocks-react/b` (off `origin/dev` = `3b6ddc4`).
Phase A content: fixtures only — `docs/product/mocks/fixtures/batch-b/*.js`. No component code.

Everything below is what my four stills need in order to reproduce their PNGs **pixel for pixel**.
Where I name a number it is read from `docs/product/mocks/mock.css` / `apps/web-launcher-mock/design-system/speed.css`;
none of it is mine to change.

---

## 1. What each frame needs

| Frame | Launcher layer | Top bar | Rows | Other layer | Focus |
| --- | --- | --- | --- | --- | --- |
| `05-playback` | — (no chrome at all) | — | — | fullscreen media | none |
| `05-return` | plain (veil + wallpaper) | `Station` / Search / Settings / Online / `21:15` | 3 rows, 4+3+4 cards | — | card `The Last of Us`, row `Continue watching`, large ring |
| `06-unsupported` | **dimmed** | same | 2 rows, 4+3 cards | dialog panel | dialog `Back` button, small ring |
| `15-quick-menu` | **dimmed** | same | 2 rows, 4+3 cards | quick-menu side panel | menu row `Settings`, small ring |

Row titles, counts and card artwork differ per frame (they are stills of the same launcher at different
moments — `Continue watching` is 4 on `05-return`/`06-unsupported` and 5 on `15-quick-menu`, and only
`05-return` has the third `All` row). These are snapshots, not one shared dataset.

---

## 2. The nine named components — what I use, and the props/variants

### `Frame` (wrapper) — all four frames
- caption strip: `pill` (`SPEC`), `num` (`v0.1 · 12.0 · 5` / `· 12.0 · 6` / `· 12.0 · 15`), `screenName`, `note` (the `<em>` sentence) — verbatim, no wrapping.
- document `<title>` per frame: `12.0 · 5 Playback`, `12.0 · 5 Return`, `12.0 · 6 Cannot play`, `Quick menu`. Note that `15-quick-menu`'s title carries no number prefix; do not synthesise one from `num`.
- layers, bottom to top. My frames need three layer kinds: `media` (opaque media), `launcher` (veil+wallpaper+top bar+rows, optionally `dimmed`), and an overlay panel (`dialog` / `quickMenu`).
- The caption strip is `z-index 30`, opaque `--bg`, 54 px tall, and it sits **over** the media layer: in `05-playback` the artwork is `inset: 0` (1920×1080) and the strip paints over its bottom 54 px.

### `TopBar` — `05-return`, `06-unsupported`, `15-quick-menu`
- brand: logo image (`design-system/assets/logo_avatar.png`, 44×44, round) + `Station` wordmark. **The mock's wordmark is Doto 800, 34 px, `letter-spacing: 0.12em`, uppercase** — `mock.css` overrides `speed.css`'s `.tv-brand .wm` (28 px / 0.06em); the PNG shows the 34 px version.
- entries: `Search` then `Settings`, each = 40×40 `.tv-ic` chip (radius 10, `rgba(18,21,20,.55)` bg, 1 px `--border`) holding an 18×18 stroke-1.8 glyph (magnifier / gear as inlined in `05-return.html`), plus a 20 px/450 `--ink-2` label, 12 px gap, 26 px between the two entries. No focus state in my frames — the bar is never focused here.
- status: 8 px `--status-ok` dot + `Online` label.
- clock: `21:15` in Doto 26 px with the two-dot colon (`.dcolon`), tabular numerals.
- all top-bar text carries `text-shadow: 0 1px 12px rgba(0,0,0,0.6)`.
- placement is absolute (`top: 44px`, `left/right: 88px`, height 76, `z-index 10`), not a flow child of `.screen`.

### `RowHead` — 3 + 2 + 2 rows
- `h2` (Instrument Sans 500, 28 px, `-0.015em`, `--ink`, shadow) + `meta` count (label font 20 px/450, `--ink-2`), 16 px gap, baseline-aligned. The `meta` is a plain number: `4`, `3`, `12`, `5`.
- `.dot-txt` stays in the markup of the old frames but `.row h2` wins; the rendered title is **not** Doto.

### `Card` — all 15 card instances across the three launcher frames
- art box 300×156, radius `--r-card` (12), `--surface` behind the image, image `object-fit: cover`.
- optional `progress` (integer percent): a 6 px track inset 14 px from left/right/bottom of the art, radius 99, `--track-bg`, fill `--accent`. Present only on `Continue watching` cards (32 / 68 / 61 / 74). Cards without `progress` draw no bar and no empty track.
- title below the art: `margin-top: 12px`, 23 px/500, `-0.015em`, single line, ellipsis, shadow.
- focused variant: the ring wraps the **art tile only** (the title stays outside the brackets, i.e. the card needs the tile wrapper the focused card has in the markup), ring is the large one, `z-index 5`.
- `Card` must accept `progress: undefined` and `focused` independently.
- Rows scroll horizontally in one `.scroller`: `gap: 40px`, `padding: 22px 10px 28px`. (No clipping/overflow is visible in my frames — all cards fit.)

### `Poster` — **not used** in batch b. (No 2:3 posters; `cover` in the dialog is a 172×248 crop of a 16:9 art, owned by `Dialog`.)

### `ListItem` — **not used** in batch b.

### `FocusRing` — 4 instances
- two sizes, both exact:
  - **large** (`bk-lg`): 32×32 arms, 8 px thick, dot 2.2 px on an 8 px grid, corners inset −12 px.
  - **small** (`bk`): 15×15 arms, 5 px thick, dot 1.5 px on a 5 px grid, corners inset −8 px.
- the ring is drawn on the focused element's own box; the parent positions it (see flag placement below).
- I need the ring **without** a built-in flag, or with the flag as a slot/child: the three placements in my frames are all different:
  - card tile → pill at `top: 10px; left: 10px` **inside** the tile;
  - dialog button → pill outside to the right, vertically centred, `margin-left: 22px`;
  - quick-menu row → pill outside to the right, vertically centred, `margin-left: 18px`.
- the pill itself (`.flag`): `--pill-active` bg, `--pill-active-ink` text, label font 15 px/500, padding 3 px 8 px, radius 4, `z-index 4`, nowrap. Text is `Focus` in all four frames.

### `Dialog` — `06-unsupported` (matches the 12.0·6 pattern other batches also draw)
- panel: `--r-panel` 18, `--panel` bg, `backdrop-filter: blur(20px)`, 1 px `--panel-border`, **1040 px wide, padding 52/60, centred at left 50% / top 46%** (not 50%).
- row: cover + text column, `gap: 40px`, `align-items: flex-start`.
- cover 172×248, `object-fit: cover`, radius 12, `flex: none`.
- title `h1`: icon + text in a flex row, `gap: 20px`, 54 px/500, `-0.03em`, `--ink`.
- error icon: 46×46, `color: var(--status-err-ink)` (`#F05268`), the red circled `!` (circle r 6.5, stroke 1.3 on a 16 viewBox; stem 1.4; dot r 0.85 filled). This is the one glyph my dialog needs — the shared layer should own it.
- body `p`: `margin-top: 16px`, 32 px, `--ink-2`, `line-height: 1.35`.
- one action: `btn` + `btn-primary` shape (radius `--r-btn` 10, `--accent` bg, `--accent-ink` text, 1 px `rgba(255,255,255,0.12)` border) **sized for the room by `.hit`**: height 78, padding `0 34px`, title font 500 at 30 px, `margin-top: 30px`, `inline-flex`, centred, nowrap. (`speed.css`'s `.btn` is 16 px serif with 11/22 padding — the frame's button is the TV-scale override, not the raw `.btn`.)
- the focused button carries the **small** ring + the flag outside right.
- Variants I need: `tone: 'error'` (red circled `!`), optional `cover`, `title`, `body`, one action with `variant: 'primary' | 'secondary'` and `focused`. Other batches add `Try again` (two-action / retry) and read-only dialogs — my frame is the single-`Back` case, and only one focus is ever drawn.

### `Keypad` — **not used** in batch b.

### `ProgressBar` — the card progress line only
- I need the thin in-card variant (6 px, radius 99, inset 14/14, `--track-bg` + `--accent` fill, width = percent). If `ProgressBar` is exposed as a standalone component, that geometry must be available as a variant (`variant: 'card'` or similar) rather than only as internal `Card` geometry — but if you fold it into `Card`, nothing else of mine needs it.

### `mock.css` / the export script
- Nothing of mine needs a shared-file change yet. Two asks in §5.

---

## 3. What the nine do **not** cover — three demands

### 3.1 `Player` screen (`05-playback`)
The frame is one full-bleed image and nothing else: no top bar, no rows, no caption except the review strip, no focus, no controls. Needs:
- `kind: 'media'` layer: artwork filling the frame `inset: 0` with `object-fit: cover`, painted **under** the caption strip.
- explicitly **no** control bar, no title, no pills, no scrim, no focus ring. (`33-player.html` is the separate v0.2 control-bar frame — it is not this one, and `05-playback` must stay bare.)
- a `controls: null` / `focus: null` contract so the port cannot drift into drawing chrome.

### 3.2 `QuickMenu` overlay (`15-quick-menu`)
A side panel over the dimmed launcher, **not** a full-screen page and not a `Dialog`: different geometry, different row shape, its own focus.
- panel: `.t-panel` geometry (`--panel`, blur 20, 1 px border, radius `--r-panel`), **460 px wide, `right: 88px`, vertically centred (`top: 50%; translateY(-50%)`), padding 26/24/24**.
- heading: `caps` — label font 450, **20 px** (`mock.css` overrides `speed.css`'s 15 px), `--ink-3`, `display: block`, `padding: 0 10px 16px`.
- rows (exactly four): height 78, padding `0 22px`, radius `--r-btn` 10, title font 500 at 26 px, `--ink-2`; `6 px` between rows.
- focused row: `--ink` text + `background: var(--quiet-hover)` (the row is a quiet-hover button, not an accent fill), **small** ring, flag pill to the right.
- the row's `confirm` flag (`Restart`, `Power off` ask again) is data only in this still — the follow-up confirm is `15-quick-menu-confirm.html`, another batch.
- **the panel must not clip its flag**: the focused row's pill starts at `row right + 18px` = 1826, i.e. 6 px *inside* the panel's right edge (1832) and ends past it, over the frame's 88 px right margin. `overflow` has to stay visible.

### 3.3 The dim treatment behind an overlay (`06-unsupported`, `15-quick-menu`)
Read this one carefully — it is the easiest way to lose a pixel match.
- The launcher behind an overlay is the **same** launcher layer, with `filter: brightness(0.42)` applied to the **whole** layer, wallpaper included. It is not a scrim and not a per-element opacity.
- The overlay panel's `backdrop-filter: blur(20px)` then samples the **already dimmed** launcher. If the dim is re-implemented as a scrim div over the launcher (or as `opacity` on a wrapper), the blur either samples undimmed pixels or the scrim also darkens the panel — either way the diff is large. So `launcher` needs a `dimmed` prop implemented as a filter on the layer itself.
- I need this as a layer option (`dimmed: true`), not as a class the frame passes down.
- the behind layer's padding is `148px 88px 0` where a plain `.screen` is `148px 88px 60px`; with top-anchored flow content my frames are unaffected, but if you ever centre content in a `launcher` layer, keep the two paddings distinct.

---

## 4. The fixture shape I assumed in Phase A (for the freeze to absorb or override)

`export const frame = { id, documentTitle, caption: { pill, num, screenName, note }, layers: [...] }`
(plus `export default frame`), one module per still, named after the frame file. Plain data, no JSX, no class names.

- `layers` is bottom-to-top; the three kinds I emit are `media`, `launcher`, `dialog`, `quickMenu`.
- `launcher` = `{ kind, dimmed?, topBar, rows, focus }`; `topBar` = `{ brand: { wordmark, logo }, entries: [{ id, label, icon }], status: { state, label }, clock: '21:15' }`; `rows` = `{ id, title, meta, cards: [{ id, title, artwork, progress? }] }`.
- `focus` = `{ kind: 'card' | 'action' | 'row', rowId?, itemId?, ring: 'large' | 'small', flag: 'Focus' }` — I keep the ring size and the pill text in data so a reviewer can see the frame's annotation without reading CSS.
- `dialog` = `{ kind, cover: { artwork, itemId }, icon: 'error', title, body, action: { id, label, variant, focused, flag } }`.
- `quickMenu` = `{ kind, heading, rows: [{ id, label, focused?, flag?, confirm? }] }`.
- Artwork is referenced by the same public-root idiom `launcher.js` uses (`/artwork/dune-part-two.jpg`, `/wallpapers/city.jpg`). **Open question:** the top-bar logo is *not* under `public/` (`design-system/assets/logo_avatar.png`), so I wrote `/design-system/assets/logo_avatar.png`. Tell me the frozen rule (Vite `publicDir`, an alias, or an explicit asset map) and I will adapt — all four fixtures take it from one key each.
- Strings are byte-verbatim from the frames, including `·` (U+00B7), `—` (U+2014) and the dialog's curly apostrophes (U+2019). The `06-unsupported` **caption** uses a straight apostrophe (`remote's`) while the dialog copy uses `’` — that asymmetry is in the source frames and must survive the port.

---

## 5. Two asks / two risks for the freeze

1. **Fonts must be loaded before export.** Every number above assumes Doto / Instrument Sans / Libre Caslon Condensed from `apps/web-launcher-mock/design-system/fonts`. If the headless export screenshots before `document.fonts.ready`, all four of my frames diff by tens of thousands of pixels on glyphs alone. Please make the export wait on font readiness and say so in the API note.
2. **Asset root.** Same question as §4: `apps/web-launcher-mock/**` is read-only for all 14 workers, so the shared layer has to resolve artwork/wallpapers/logo from wherever it builds. Give me the frozen convention and I will re-point the fixtures (one key per asset).

Risks I can already name for my four frames, in case they bite other batches too:
- the 34 px Doto wordmark (mock override) vs 28 px in `speed.css`;
- `top: 46%` dialog centre;
- the quick-menu flag overflowing the panel edge (§3.2);
- `filter: brightness(0.42)` + `backdrop-filter: blur(20px)` interaction (§3.3);
- the caption strip painting over the player's media (bottom 54 px, opaque `--bg`).

---

## 6. Phase A: what I checked, and what is still unverified

Checked (script over the four `.html` files vs the four fixtures, 66 assertions, all pass): caption `pill`/`num`/`screenName`/`note` and `<title>` byte-for-byte; the ordered image sequence (logo, then every card/cover artwork path); top-bar wordmark, entry labels, status label and clock; row titles and counts; card titles; the progress values and *how many* cards carry a bar; which card is focused; `dimmed` present exactly on the two overlay frames; dialog title/body/action/flag/cover; quick-menu heading, row labels and which row is focused.

Not verified — Phase A has no build:
- no React code, so no component behaviour, no layout, no pixel diff yet;
- the numbers in §§2–3 are read from `mock.css` / `speed.css` by eye, not yet measured against a render;
- whether the frozen components can hit 0 differing pixels for each of my four frames — that is the Phase B gate, and anything I cannot reproduce without changing a design value I will stop and report rather than adjust.
