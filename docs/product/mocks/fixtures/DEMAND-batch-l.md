# Component demand list — batch `l` (frames 40, 42, 50, 51)

Phase A report to the design line. What the four frames in this batch need from the shared
layer: every component, every prop or variant, and everything the nine named components
(`TopBar`, `RowHead`, `Card`, `Poster`, `ListItem`, `FocusRing`, `Dialog`, `Keypad`,
`ProgressBar`) do not obviously cover.

Frames: `40-smart-home` (v1.0), `42-nas-library` (v0.2), `50-live-rows` (v0.2),
`51-live-channels` (v0.2). Fixtures: `docs/product/mocks/fixtures/<frame>.js` — plain data,
no markup, one per frame.

**Not needed by this batch:** `Dialog`, `Keypad`. No frame of mine opens a dialog, draws a
keypad, or has a `.weak` half-strength bracket.

---

## 1. Frame / screen wrapper

All four frames are the 1920×1080 canvas with the caption strip. Screen-level needs:

| Need | Used by | Detail |
| --- | --- | --- |
| caption strip | all four | `SPEC` pill + `.num` + `.screen-name` + `<em>`, verbatim from the fixture (`pill`, `num`, `screenName`, `em`). 54 px opaque strip, `--bg`, top border `--panel-border`, 20 px label font, `em` ellipsizes. |
| wallpaper + veil | all four | `.screen` background is `--mock-veil` (80/82/88 % `rgba(11,12,12,·)`) over `design-system/assets/wallpapers/wallpaper-crop.jpg` — the mock's veil, **not** speed.css's `--scrim`, and not the shell's adaptive value. |
| `bare` layout | 51 | no top bar, `padding-top: 88px` instead of 148. |
| `live-home` layout | 50 | the scroller padding drops to `14px 10px 16px` (`live.css .screen.live-home .scroller`). Three live rows plus the channel sub-line do not fit in the default `22px 10px 28px`: the third row's second line lands under the caption strip. **The wrapper needs a per-screen scroller hook** (a variant class, a layout id, or scroller padding from the fixture's `screen.layout`); without it frame 50 cannot be reproduced at 0. |
| page head | 42, 51 | `caps` line (`Live`, 20 px), `page-title` (52 px Instrument Sans 500, `-0.03em`), optional review tag beside the title (absolutely placed at `left: 100%`, `margin-left: 22px`, vertically centred), optional sub line under it (`SMB share · 2 folders connected · the files stay on the share`, 22 px label `--ink-2`, `margin-bottom: 26px`). This is not one of the nine — call it `PageHead`. |
| footer hint | 42, 51 | `p.hint` 22 px `--ink-2`, `max-width: 1080px`, `margin-top` 30 (42) / 26 (51). Call it `Hint`. |
| focus flag text | all four | one focus per screen; the pill text differs (`Focus` on 40/42/50, `Focus · OK plays` on 51). Fixtures carry `focusFlag` at frame level and `focus: true` on the focused card/row. |

## 2. `TopBar`

Used by 40, 42, 50 — identical in all three, no variant needed beyond what `01-home` asks
for:

- brand: `logo_avatar.png` (44 px round) + `Station` dot-matrix wordmark (34 px, `--font-dot`, 800, `.12em`, uppercase), **plain variant**: no right border, no padding-right (`mock.css .tv-brand.plain`) because there is no tab bar.
- two named entries, each a 40 px `.tv-ic` rounded box holding a 40×40 stroked icon plus a 20 px label: `Search`, `Settings`, 26 px apart.
- network status: 8 px `--status-ok` dot + 20 px label `Online` (non-focusable). Needs the `offline` variant too — `--status-err-ink` dot + `Offline` (`01-home-offline`), same component.
- clock: `21:15` in `--font-dot`, tabular numerals, with the two-dot colon (`.dcolon`, two 0.12em dots in a column, `currentColor`). The dots are part of the component, not the string.
- text shadows on wordmark, entry labels, net label and clock (`0 1px 12px rgba(0,0,0,.6)`) — these are pixel-visible over the wallpaper.

51 has no top bar at all (`bare`).

## 3. `RowHead`

Used by 40 (×3), 42 (×2), 50 (×3).

- `title`: dot-matrix 26 px, `'ROND' 20`, 700, `.08em`, uppercase, `--ink`, text-shadow `0 1px 12px rgba(0,0,0,.55)`.
- `meta`: the hub's count to the right (20 px label `--ink-3`), baseline-aligned, 16 px gap. Renders even when it exceeds the number of cards drawn (40's `Continue watching` shows `5` with 4 cards; 50's `News` shows `42`).
- `specTag`: optional review pill in the flow of the heading (`position: static`, 15 px pill, `--pill-active` / `--pill-active-ink`). Present on 40's smart-home row, 42's both rows (the path `nas-01 › media › movies`), 50's Favourites row.
- **Shared-CSS fold request:** `.row-head .spec-tag { position: static }` is declared identically in `smart-home.css`, `live.css` and `v02.css`. Once `RowHead` owns the tag it belongs in `mock.css` (or the component), not in three per-frame sheets.

## 4. `Card`

One card shape (300 px wide, 156 px art, 12 px radius, title 12 px under the art, optional 6 px
sub 6 px under that), **four art flavours** in this batch. Please expose them as variants of
`Card` (an `art` variant or a slot) rather than four components:

### 4a. poster art — 40 rows 1–2, 42 both rows

`Poster` (image, `object-fit: cover`, fills the 156 px box) + optional `ProgressBar` over the
art (`width: 32/68/61/74 %`). Used by 40 `Continue watching`; 40 `Recently played` and 42
have no bar.

### 4b. icon art (smart home) — 40 row 3

Art box is `--surface` with a 1 px `--border` outline, a centred 62 px stroked icon in
`--ink`. Props: `icon` (domain name), `title`, optional `subtitle`.

- `sh-dev` variant: `sub` is 21 px instead of 19 px (five device cards).
- `state: 'offline' | 'unavailable'`: icon and sub both drop to `--ink-3`, the card keeps its place and its title. Two examples in the frame: `Bedroom blinds` / `Unavailable`, `Floor lamp` / `Offline`.
- Scenes (`Movie night`, `Lights out`, `Home`) carry no `subtitle` at all — no readback line, no reserved `min-height` gap. (The frame's `Home` card is drawn exactly like the two scenes: house icon, no status line.)

### 4c. channel art (live) — 50, all three rows

**This is the one the nine do not cover.** `.card.lv`:

| Prop | Detail |
| --- | --- |
| `number` | `live.number` from the hub, drawn top-left **inside** the art box: 22 px, 450, `--font-label`, `--ink-2`, `left: 16px; top: 12px`. Optional — absent means the number is simply not drawn. |
| icon | centred 62 px stroked **TV** icon (rect + stand), `--ink`, `fill: none`, 1.6 stroke. Never a borrowed poster. |
| `now` | two-case value (see §7). Present programme → second line is its title, plus a 6 px `ProgressBar` at the art box's bottom inset (14 px) showing the hub's progress. Missing → **no bar at all**, second line is `No programme info` in `--ink-3`, and the card keeps its place (`.card.lv.no-epg`). |
| `title` | 23 px, same as a poster card. |
| `sub` | 21 px (not 19). |
| focus flag | on a channel card the focus pill moves to the **top-right** (`left: auto; right: 10px`) so it never covers the channel number at the top-left. Every other card in the batch keeps it top-left. |

### 4d. viewAll art — 50, last card of every row

**Also not covered by the nine.** A card-shaped tile with no poster: the art box is
transparent with a **dashed** `--border-strong` outline, a centred 54 px stroked chevron in
`--ink-2`, and the title in `--ink-2` (`All 5` / `All 4` / `All 42`). No subtitle, no bar.
Routing (`V0.2-WIRE §7`: LIVE → 51) is behaviour, not pixels, but the card is the entry to 51.

## 5. `FocusRing`

- `bk bk-lg` (32 px arms, 8 px dot grid, 2.2 px dots) around the **tile only** — the title sits outside the brackets — on 40, 42, 50.
- The same `bk-lg` around a **full-width row** on 51 (`lv-ch`), i.e. a row-level focus variant, not just a card variant.
- The pill (`flag`): 15 px, `--pill-active` / `--pill-active-ink`, 4 px radius, `3px 8px`. Three placements in this batch: **inside tile top-left** (default, 40/42), **inside tile top-right** (50 channel card), **above the row, right-edge-aligned to it** (51, `left: 0; top: -36px` — the list's 44 px top margin is what keeps it clear of the page title).
- No weak (45 %) focus anywhere in this batch.

## 6. `ProgressBar`

Same visual (6 px, 99 px radius, track `--track-bg`, fill `--accent`) in two placements:

- **over the art**, inset 14 px left/right/bottom, `width: N%` — 40 `Continue watching`, 50 channel cards.
- **in the now column** on 51: a block-level bar, full column width, `margin-top: 12px`. Same treatment, different geometry, so the value should be a prop (`0–100`) and the placement the parent's.

Values in this batch are literal percentages from the frames (32/68/61/74, 55/30/8/72,
45/63/20). The frames do not convert `progressMs`; the fixtures store the percentage the
mock draws.

## 7. Shared shapes the fixtures use

Two value shapes appear in more than one frame of this batch — the ones the named
components do not already imply:

```js
// a channel's programme information; the hub either sent one or did not
now  = { kind: 'programme', title, timeRange?, progress }   // timeRange only on 51
     | { kind: 'missing', text }                            // 'No programme info'
// next: { label: 'Next', title, at } | null                 // 51
```

Channel cards (50) use `now` without `timeRange`; group rows (51) use it with a time range.
Both draw the same bar. If the frozen fixture format wants this flattened, I adapt.

## 8. Gaps — things the nine named components do not cover

1. **Live channel card** (4c) — TV icon + `live.number` + now line + bar + `no-epg` variant.
2. **viewAll card** (4d) — dashed art, chevron, `All N` title.
3. **Channel row** (51) — the four-column list row the live group page is made of: grid `84px 430px 1fr 330px`, column-gap 32, `padding: 0 28px`, `min-height: 118px`, `margin-top: 20px`, `--surface`, 1 px `--border`, 14 px radius. Columns: number (24 px, `--ink-3`), name (32 px title font, ellipsis), now (title 26 px + range 20 px `--ink-3` + bar; or `No programme info` 24 px `--ink-3`), next (right-aligned: `Next` 18 px uppercase label, title 24 px `--ink-2`, time 19 px `--ink-3`). No EPG leaves the next column **empty**, not absent. This is not `ListItem` (that is icon + name + chevron/state) — either a new component or an explicit `ListItem` variant.
4. **`PageHead`** — caps + page title + review tag beside it + sub line (§1).
5. **`Hint`** — the 22 px footer line.
6. **`SpecTag` / `Flag`** — the review pill as one primitive with placement variants (in the row head, beside a page title, inside a tile top-left / top-right, above a row).
7. **Icon set** — 62 px stroked icons in `--ink`, `fill: none`, 1.8–1.6 stroke, round caps/joins, referenced from the fixture by domain name:
   - smart home: `scene` (two four-point sparkles), `home` (house), `light` (bulb), `thermostat` (thermometer), `fan` (three blades), `cover` (slats), `switch` (pill toggle).
   - live: `tv` (rect + stand).
   - viewAll: `chevron-right`.
   - top bar: `search`, `settings` (the gear) — same set `TopBar` needs.
   - Two smart-home icons (`thermostat`, `switch`) have a **filled dot inside an otherwise stroked path** (`fill: currentColor; stroke: none`) — the set has to allow `currentColor` for that knob, and `--ink-3` when the card is offline/unavailable.
8. **Card art as a variant, not a component per flavour** (§4): if `Card` only takes a poster today, 40 and 50 both stop at the wrapper.

## 9. Pixel-0 risks worth settling in the frozen layer

- **Fonts.** `mock.css` `@import`s `../../../apps/web-launcher-mock/design-system/speed.css`; the three faces (Instrument Sans, Libre Caslon Condensed, Doto) are loaded from `design-system/fonts/`. The Vite app must resolve that same `@import` and keep `font-variation-settings: 'ROND' 20` on the dot-matrix titles. Any substitute face fails the diff on every frame.
- **Images.** Fixtures store the public-root paths `launcher.js` uses (`/artwork/…`, `/wallpapers/…`); stage-0 has to serve or alias `apps/web-launcher-mock/public` (read-only) — or publish a different convention and I rewrite the four fixtures.
- **`--mock-veil`** is the mock's own scrim (80–88 %), not `--scrim` from speed.css, and `--frame-wallpaper` points at `wallpaper-crop.jpg` from `mock.css`. Both are frame-level and shared.
- **Text shadows.** Top bar text, row titles, card titles and subs all carry them; they are visible against the wallpaper and part of the diff.
- **`.sh-art` / `.lv-art` are the same box** (`flex`, centred, `1 px solid var(--border)`), and `.va-art` differs only by the dashed outline and transparent background. One flex-centred icon-art box with a `border: solid \| dashed` switch reproduces all three.

## 10. Per-frame component matrix

| | 40 smart home | 42 NAS library | 50 live rows | 51 live group |
| --- | --- | --- | --- | --- |
| caption strip | ✓ | ✓ | ✓ | ✓ |
| `TopBar` | ✓ | ✓ | ✓ | — (`bare`) |
| `PageHead` | — | ✓ (tag beside title + sub) | — | ✓ (caps + title) |
| `RowHead` | ✓ ×3 (+tag on the smart-home row) | ✓ ×2 (+path tag on both) | ✓ ×3 (+tag on Favourites) | — |
| `Card` poster | ✓ ×4, ×4 (bars on the first row) | ✓ ×5, ×3 | — | — |
| `Card` icon art | ✓ ×8 (2 dimmed, 5 with subs) | — | — | — |
| `Card` channel | — | — | ✓ ×4, ×3, ×4 (1 `no-epg`) | — |
| `Card` viewAll | — | — | ✓ ×3 | — |
| `ChannelRow` | — | — | — | ✓ ×5 (1 `no-epg`) |
| `FocusRing` + flag | ✓ tile | ✓ tile | ✓ tile (flag top-right) | ✓ row (flag above) |
| `ProgressBar` | ✓ ×4 (over art) | — | ✓ ×10 (over art) | ✓ ×4 (in column) |
| `Hint` | — | ✓ | — | ✓ |
| `Dialog` / `Keypad` | — | — | — | — |
