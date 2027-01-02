# Response to the external visual design review (2027-01-01)

Answers `docs/qa/visual-design-review-20270101.md` + `docs/qa/visual-design-drift-20270101.png`
(`origin/docs/visual-design-review-20270101` @ `65e1823`). Design line, 2027-01-01.

Baseline checked: the installed build **`66bed7a`** and `origin/dev` = `f43502d`. The review's QA
screenshots are the older `snap-20270101-2103` set, so four build items it lists have already
landed and are marked **already fixed - verify, do not re-open** below.

Verdict: the three systematic mock deviations from the confirmed Speed rules (every row title in
all-caps Doto, red progress everywhere, framed list rows) are mine and I accept them; most build
items are shell-side; one is a hub string bug; a few of my own numbers are accepted with a
condition.

## 1. Item by item

| # | item | verdict | owner | reason |
|---|---|---|---|---|
| P0-1 | poster wall cards 2:3 in the build (W1) | **accept - already fixed (F-35)** | shell | Mock `20-poster-wall` was already 6 x 2:3 and the review itself notes the later F39 shot is portrait; verify on `66bed7a+`, do not re-open. |
| P0-2 | detail page: full-width red Play bar, truncated hint, no synopsis/versions/episodes | **accept** | shell | Mock `21-item-detail` draws the compact button + synopsis + versions + episodes. Tracks are not on this page by architect ruling (they live in the playback menu). |
| P0-3 | two focus rings at once on quick menu and error dialog | **accept** | shell | Rule is *"One focus per screen"* (mocks README, Focus). `15-quick-menu`, `06`, `52` keep a single ring; shell must not paint the background ring while an overlay or dialog is open. |
| P0-4 | home does not scroll to the focused row after Back | **accept - already fixed (F-36)** | shell | Fixed in `66bed7a`; keep as a regression case. |
| P0-5 | every row title in the mocks is uppercase Doto | **accept (rule change, mine)** | design | See section 2. The quantity argument is right: 3-4 rows per page turns "one or two accents" into the voice of the screen. |
| P1-6 | wordmark and clock are not Doto in the build | **accept** | shell | Mock keeps `STATION` 34 px Doto and the clock 26 px Doto - the review is right that these are Speed's only identity moments. |
| P1-7 | build top bar: no Settings, usually no clock, extra "All videos" label | **partially accept** | shell | `Settings` entry and the un-clipped clock already landed (R4 #6, in `66bed7a`, verified). Left: the extra tab text (a hub/shell string). The mock's 18 px icon + label shape is **not** agreed - manager decision: top-bar glyphs stay label chips; changing that is a new owner decision. |
| P1-8 | build home: ~1.24:1 cards, purple placeholder, one row only | **accept** | shell | Mocks are 16:9. A missing poster is `--surface` + hairline + a centred title (or first-letter monogram) in secondary ink - never purple, no inner frame. |
| P1-9 | build focus ring wraps the art and the title | **accept** | shell | Mock rule: the brackets wrap the art tile only (`.tile` in `mock.css`); the card title sits outside the ring. |
| P1-10 | progress bars red everywhere (mocks: home, 32, 33, 50, 51, 22) | **partially accept** | design | Red progress came from the older Android token table (`SpeedRed ... progress, small accent only`) and my `.prog { background: var(--accent) }`. But a red line on nearly every live card does break *"red = this is it"*. Accept: progress becomes `--ink` on a translucent track; red goes back to the primary action and the active-selection dot. |
| P1-11 | framed list rows in the mocks (21 episodes, 22, 51, 12/12a, 13, 14, 91) | **accept** | design | `.set-row` / `.key` / `.fl-row` use `--surface` + `--border`. Convert to open rows: no fill, 1 px `rgba(242,241,236,.08)` separators or spacing only, row height >= 72 px, focus brackets unchanged. |
| P1-12 | build appearance page is a list and its values are red | **accept** | shell | Mock `08-appearance` is the swatch picker; a plain value is `--ink-2`, red never marks a value. |
| P1-13 | build live channel cards flat, "No programme info" tiny and faint | **accept** | shell | Mock `50`/`51`: stroked TV icon + channel number top-left, programme line and the no-programme line at >= 20 px (colour token: see #17). |
| P1-14 | build error surfaces are full-screen, show raw backend text, full-width red Try again | **accept** | shell | Mocks: centred dialog, compact left-aligned button, red circled `!`. Raw text is already forbidden by `FAILURE-COPY.md` rule 3 (no logs, no network detail); "cannot read file: entity not found" must be replaced by user copy from that table. |
| P1-15 | build lock focus key is dark, not a beige fill | **accept** | shell | Mock `100-103`: the focused key is `--pill-active` fill with `--pill-active-ink` digits plus the brackets. |
| P1-16 | mock type sizes: card title 23, sub 19, `.kind` 18, live "NEXT" 18 caps, dense mode 21/18 | **accept** | design | Card title >= 24, secondary/meta >= 20, "Next" in sentence case; delete the `.screen.dense` shrink and use fewer rows instead. |
| P1-17 | tokens: `--ink-3` #7E827F vs #9A9E9B, panel rgba(16,19,18,.88) vs rgba(18,21,20,.88) | **partially accept** | design | Panel value accepted. `#9A9E9B` appears nowhere in the repo today (grepped `docs/` and `apps/web-launcher-mock/`); if Jun confirmed it, I change the token in `speed.css` + my overrides and shell copies it - please point me at where it was recorded so the docs say so too. |
| P2-18 | lock 102 error line has no icon | **accept** | design + shell | Add the red circled `!` before the line (design-system rule: an error carries colour **and** icon **and** text). |
| P2-19 | plugin switch is red when on | **accept** | design | That is `speed.css`'s own `.switch.on { background: var(--accent) }` primitive, not a mock invention: on-state becomes beige/green, off stays grey; shell copies. |
| P2-20 | duplicate cards (Backyard Friends x2, Big Buck Bunny x3) | **accept, not design** | hub / QA | Merging one work across sources is hub/WIRE behaviour; the rest is test data - label it as such on the shot. |
| P2-21 | mixed CJK/English row titles in the build | **partially accept** | hub | Row titles are English on dev now (#9c, `home.rs` `area_label`). Still Chinese in hub: `VIEW_ALL_LABEL = "查看全部"` and the empty-slot `去接入内容` + its subtitle. Mocks are English-only. |
| P2-22 | search keyboard: thin-line focus, small keys, no wallpaper | **accept** | shell | Mock `11-search-keyboard` already has `.key.focus` beige fill + brackets, 160 x 92 keys, and the wallpaper. |
| P2-23 | v0.1 pages have no wallpaper | **accept** | shell | Default wallpaper is Mosaic in both versions. |
| P2-24 | Back from an error returns to home (F-41) | **accept - already fixed** | shell | F-41 verified pass on the VM (`Back` returns to the page the failure came from). |
| P2-25 | mock `09-plugin-on` is dense (widget + 4 rows, shrunk type) | **accept** | design | Drop `.screen.dense`: the widget gets its own strip and at most two content rows. |

## 2. The Doto question (P0-5): which rule the mocks and the shell follow

The reviewer is right, and the mistake is mine. `docs/product/mocks/README.md` and
`apps/web-launcher-mock/design-system/README.md` both say the wordmark and the **content-row
titles** use Doto as "the one or two loud moments a screen gets", and `mock.css` repeats that next
to the `.row h2` rule. That sentence was written for a screen with one row. Every real home page
here carries 3-4 rows (home: 3, live: 3, plugin home: 4), so an uppercase 26 px dot-matrix head
repeats four times down the screen: the accent becomes the screen's default voice, which fails
"about 90 % quiet" and is also the weakest legibility at 3 m (dot glyphs, wide tracking).

**Rule from now on, for mocks and shell alike:**

- **Row heads are Instrument Sans 500, sentence case, 28 px, `--ink`; the count is >= 20 px in the
  secondary ink.** No row head uses Doto, on any page.
- **Doto keeps three jobs only**: the `STATION` wordmark (34 px), the clock (26 px, tabular), and
  at most **one** hero per screen - e.g. the item detail title, the now-playing track name.
- The design-system README, the mocks README ("Titles keep two voices") and the `mock.css`
  comment all state the old rule and must be corrected in the same batch as the frames.
- This also settles P1-6: the build should use Doto for wordmark + clock and Instrument Sans for
  row heads - exactly the split above.

## 3. Routing: design-side vs shell-side

**Design-side (mocks, `mock.css`, `speed.css`, design docs):** P0-5, P1-10, P1-11, P1-16, P1-17,
P2-18, P2-19, P2-25.
**Shell-side (build):** P0-2, P0-3 (P0-1 and P0-4 already fixed - verify), P1-6, P1-7 (only the
extra tab text and the clock/Settings pixels that remain), P1-8, P1-9, P1-12, P1-13, P1-14,
P1-15, P2-22, P2-23 (P2-24 already fixed - keep as regression).
**Hub-side:** P2-21 (`VIEW_ALL_LABEL`, the empty-slot title/subtitle) and P2-20 (dedupe across
sources, or a note that the duplicates are test data).

## 4. Proposed design batch (waiting on the manager; freeze stands)

One batch, no new screens, all of it inside `docs/product/mocks/**` plus
`apps/web-launcher-mock/design-system/speed.css`:

- **A - row heads** (all ~28 frames with a row head, incl. `01-home`, `04`, `09`, `10`, `20`,
  `21`, `22`, `30`, `31`, `34`, `42`, `50`, `52`, `60`, `61`, `71`, `80`, `81`, `90`): Doto -> the
  28 px Instrument Sans rule; README + design-system README + `mock.css` comment corrected.
- **B - progress** (`01`, `01-home-offline`, `02`, `05-*`, `09`, `10`, `15-*`, `21`, `22`, `32`,
  `33`, `50`, `51`, `52`, `53`, `60`, `61`, `71`, `80`, `81`, `90`): `.prog` accent -> `--ink`.
- **C - open list rows** (`12`, `12a`, `70a`, `07*`, `13`, `14`, `21` episodes, `22`, `51`, `91`,
  `110`, `112`, `113`): drop the row fill/border for separators, height >= 72.
- **D - type floors + no dense mode** (`09`, `11-search-keyboard`, `20`, `21`, `30`, `31`, `34`,
  `50`, `51`): card title >= 24, secondary >= 20, "Next" sentence case, `.screen.dense` removed.
- **E - tokens and small fixes** (`speed.css` `--ink-3` -> `#9A9E9B` once confirmed, `--panel`
  -> `rgba(18,21,20,.88)`, `.switch.on` off accent; `102` red circled `!`).
- Re-render the touched PNGs at 1920 x 1080 and rebuild `play-frames.js`.

Cost: about 40 of the 59 frames are re-rendered in one pass - a day of design work, no new
screens. If the manager wants it now I start with A + B (they are the three confirmed Speed rules
and they change every screen), then C/D/E. Otherwise it goes to v0.3 unchanged.