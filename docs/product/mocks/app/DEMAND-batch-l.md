# Batch `l` — demand list against the frozen API (frames 40, 42, 50, 51, 53)

**Status (API.md §9, family ownership).** Batch l owns `liveGroup` (51) and
`livePlaying` (53): both are ported in this branch and export at **0 differing
pixels**. 40 and 50 stay on `rows` and wait for the stage-0 writer's `Card`
icon-art variant (§4 below is the request); 42 is `rows` + `PageHead` + `Hint`
and ships with pass 2.

| what batch l ships | file |
| --- | --- |
| `liveGroup` view | `src/views/LiveGroupView.jsx` |
| `livePlaying` view | `src/views/LivePlayingView.jsx` |
| `ChannelRow` (51) | `src/components/live/ChannelRow.jsx` |
| `LivePlayer` (53) | `src/components/live/LivePlayer.jsx` |
| fixtures | `src/fixtures/51-live-channels.js`, `src/fixtures/53-live-playing.js` |

No new stylesheet: both frames link `live.css` from `sheets`, which already owns
`.lv-ch` / `.lv-bar` / `.lv-shade` / `.lv-on-air` / `.lv-strip`, and no glyph is
needed by either — so nothing is requested for `src/css/` or `components/*/icons.jsx`.

**Two things still owed by the stage-0 writer** (sent to him directly as well):

1. **Register the two views** — `liveGroup` → `LiveGroupView`, `livePlaying` →
   `LivePlayingView`, in `views/index.js` (or land the §9 step-1 glob of
   `./views/*.jsx`, which registers them by file). Each view file exports both a
   named and a default export, so either convention works.
2. **`Card` icon-art variant** for 40 and 50 — §4 below.

---

Base: `origin/design/screens-2` @ `d8f40cf`. Fixtures on the frozen contract:

| frame | fixture | `view` | `sheets` | screen variant | owner / state |
| --- | --- | --- | --- | --- | --- |
| 40 smart home row | `src/fixtures/40-smart-home.js` | `rows` | `smart-home` | — | waits on `Card` |
| 42 NAS library | `src/fixtures/42-nas-library.js` | `rows` + `screen.page` + `screen.hint` | `smart-home` | — | pass 2 (`PageHead`, `Hint`) |
| 50 live rows | `src/fixtures/50-live-rows.js` | `rows` | `live` | `live-home` | waits on `Card` |
| 51 live group channels | `src/fixtures/51-live-channels.js` | `liveGroup` | `live` | `bare` | **batch l — 0 diff** |
| 53 live playing | `src/fixtures/53-live-playing.js` | `livePlaying` | `live` | — | **batch l — 0 diff** |

No colour, font size, radius or geometry number in any of the four (§1, §5). Progress is
a `0–100` number (B stays a token in `.prog`), the framed channel rows are the sheets' boxes
(C stays in the sheets), the `sh-dev` / `lv` tokens only select a family whose sizes live in
those sheets (D).

## 1. How the frozen API settled my Phase-A asks

| Ask | Settled by | Fixture now says |
| --- | --- | --- |
| icon art box (40, 50) | §4 `Card` icon-art variant | `icon: 'scene' \| 'home' \| … \| 'tv'` (name, resolved by the view) |
| channel number inside the art box (50) | §4 `Card` … `number` | `number: 1` |
| second line (40, 50) | §4 `Card` … `sub` | `sub: 'News at nine'`, `sub: 'On · 50%'` |
| viewAll tile (50) | §4 `Card` … `viewAll` variant | `{ variant: 'va', title: 'All 5' }` |
| channel row (51) | §4 new `ChannelRow` | `screen.channels[]` |
| live channel card (50) | §4 new `LiveChannelCard` | card objects with `variant: 'lv'` |
| page head (42, 51) | §4 new `PageHead` | `screen.page { title, specTag?, sub? }` / `{ caps, title }` |
| footer line (42, 51) | §4 new `Hint`, A4 `hint: { text, variant }` | `hint: { text, variant: 'sh-hint' }` / `'lv-hint'` |
| row spec tag (40, 42, 50) | §4 `RowHead` … `specTag` | `specTag: 'One action in place · no panel'` |
| one pill primitive | §4 new `SpecTag` | not named in a fixture — the host places it |
| glyphs | §4 + A5 (writer lands them; demand doc lists ids) | `icon: '<name>'` |
| 50's tighter scroller | "a view prop, not a fixture number" | `screen.variant: 'live-home'` |
| 42's view | A3 (`rows` gains `screen.page` / `screen.hint`) | `view: 'rows'` |
| 51's view | A3 | `view: 'liveGroup'` |
| `.row-head .spec-tag` fold | accepted by the design line | no fixture impact |

## 2. Glyphs this batch needs (A5 — ids + exact path data)

Copied verbatim from `40-smart-home.html`, `50-live-rows.html`. Each glyph's own
`fill` / `stroke` / `stroke-width` / caps / joins are the frame's, not a wrapper's; the box
size is CSS (`.sh-art .ico`, `.lv-ico` 62 px; `.va-art .va-ico` 54 px), so no glyph carries
`width` / `height`.

| id | frame | markup |
| --- | --- | --- |
| `scene` | 40 ×2 | `<svg class="ico" viewBox="0 0 24 24"><path d="M11.4 4.2l1.7 4.2 4.2 1.7-4.2 1.7-1.7 4.2-1.7-4.2L5.5 10.1l4.2-1.7Z"/><path d="M18.2 14.8l.8 1.9 1.9.8-1.9.8-.8 1.9-.8-1.9-1.9-.8 1.9-.8Z"/></svg>` |
| `home` | 40 | `<svg class="ico" viewBox="0 0 24 24"><path d="M3.5 11.2 12 4.6l8.5 6.6"/><path d="M6 10.6V19.4h12v-8.8"/><path d="M10.4 19.4v-4.6h3.2v4.6"/></svg>` |
| `light` | 40 | `<svg class="ico" viewBox="0 0 24 24"><path d="M12 3.5a6 6 0 0 0-3.5 10.9V17h7v-2.6A6 6 0 0 0 12 3.5Z"/><path d="M9.6 20.2h4.8"/></svg>` |
| `thermostat` | 40 | `<svg class="ico" viewBox="0 0 24 24"><path d="M12 4.8a2 2 0 0 0-2 2v7.1a3.6 3.6 0 1 0 4 0V6.8a2 2 0 0 0-2-2Z"/><circle class="knob" cx="12" cy="16.9" r="1.6"/><path d="M12 9v6.4"/></svg>` |
| `fan` | 40 | `<svg class="ico" viewBox="0 0 24 24"><g transform="translate(12 12)"><circle r="2"/><path d="M0-2.4C.9-4.2 2.6-7.2 4.6-6.4 6.2-5.8 5.6-3.4 3.2-2.4 2.2-2 .9-2.1 0-2.4Z"/><path transform="rotate(120)" d="M0-2.4C.9-4.2 2.6-7.2 4.6-6.4 6.2-5.8 5.6-3.4 3.2-2.4 2.2-2 .9-2.1 0-2.4Z"/><path transform="rotate(240)" d="M0-2.4C.9-4.2 2.6-7.2 4.6-6.4 6.2-5.8 5.6-3.4 3.2-2.4 2.2-2 .9-2.1 0-2.4Z"/></g></svg>` |
| `cover` | 40 | `<svg class="ico" viewBox="0 0 24 24"><rect x="4" y="4.5" width="16" height="14" rx="2"/><path d="M4 8.6h16M4 12.5h16M4 16.4h16"/></svg>` |
| `switch` | 40 | `<svg class="ico" viewBox="0 0 24 24"><rect x="3" y="8.2" width="18" height="7.6" rx="3.8"/><circle class="knob" cx="15.6" cy="12" r="2.1"/></svg>` |
| `tv` | 50 ×11 | `<svg class="lv-ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="5" width="18" height="12" rx="2"/><path d="M8.5 20h7M12 17v3"/></svg>` |
| `chevron-right` | 50 ×3 (viewAll) | `<svg class="va-ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M9.5 5l7 7-7 7"/></svg>` |

Two glyphs (`thermostat`, `switch`) carry a classed `<circle class="knob">` which
`smart-home.css` fills (`fill: currentColor; stroke: none`) while the rest of the glyph stays
stroked — a two-tone glyph that dims with everything else when the card is offline / unavailable.

## 3. Fixture token → the classes the existing sheets key on

The writer owns this mapping (fixtures carry no class names); it is the one thing both sides
must agree on, recorded here so the pass-3 implementation is checkable:

| fixture token | sheets' classes |
| --- | --- |
| card `variant: 'lv'` (and `icon: 'tv'`) | `.card.lv`, art box `.art.lv-art`, glyph `.lv-ico`, number `.lv-num` |
| card `noEpg: true` (50) | `.card.lv.no-epg` — no `.prog`, `--ink-3` second line |
| card `variant: 'va'` (50) | `.card.va`, art box `.art.va-art`, glyph `.va-ico` |
| card `icon: 'scene' …` (40) | `.art.sh-art` + `.ico` in the 156 px art box |
| card `variant: 'sh-dev'` (40 devices) | `.card.sh-dev` — `.sub` one step larger |
| card `dim: 'offline' \| 'unavailable'` (40) | `.card.offline` / `.card.unavail` (note the second is `unavail`, not `unavailable`) |
| `screen.variant: 'live-home'` (50) | `.screen.live-home` — the tighter `.scroller` |
| `screen.variant: 'bare'` (51) | `.screen.bare` |
| `hint.variant: 'sh-hint'` / `'lv-hint'` | `.hint.sh-hint` / `.hint.lv-hint` |
| `channelrow` (51) | `.lv-ch`, `.n`, `.name`, `.lv-now` (`.t`, `.at`, `.lv-bar`), `.lv-next` (`.lbl`, `.t-can`, `.at`), `.lv-none` |
| `ProgressBar` in the now column (51) | `.lv-bar` + `<i style="width: 55%">` |

## 4. Still open against `API.md`

1. **40's offline / unavailable readback.** `§4 Card` lists the icon-art variant, `number` and
   `sub` but not how a smart-home card says the hub's `Offline` / `Unavailable`. My fixture
   passes `dim: 'offline' | 'unavailable'` (mapped to `.card.offline` / `.card.unavail`, §3).
   A2's `dimmed: true` is the overlay layer, so it does not cover this. Confirm the prop name, or
   tell me which of Card's existing props to use (`inert`? — the frame does not use `.card.inert`).
2. **50's no-EPG switch.** `LiveChannelCard` is new in §4 but the API is silent on how a card
   says the hub sent no programme. My fixture passes `sub: 'No programme info'` + `noEpg: true`
   and omits `progress`. Confirm or rename.
3. **Family token on 40's three scenes.** In the frame markup the scenes carry **no** card class
   at all (only devices carry `sh-dev`), so `icon` is the only family hint on a scene, and the
   art box's `.sh-art` has to come from the component. If the writer wants an explicit token on
   every icon card (`variant: 'smart-home'` on all 8), say so and I add it in one line.
4. **The viewAll chevron.** §4 says the `viewAll` variant draws the dashed outline, no art and a
   big chevron, so the fixture carries `{ variant: 'va', title: 'All 5' }` with no `icon` — the
   `chevron-right` glyph is listed in §2 for `icons.jsx` / the variant, not passed per card.
5. **`RowHead`'s prop name.** Fixtures now use `specTag` (§4); `RowHead.jsx` at `eda0614` still
   takes `pill`. The single writer's pass covers it — flagging it so it is not read as a typo.
6. **42 was offered pass 2 by the design line.** 42 needs nothing from pass 3: `rows` + `PageHead`
   (h1, tag beside it, summary line) + `Hint`. Yes, please ship 42 in pass 2 if the `rows` view
   gets `screen.page` / `screen.hint` there; 40 is likewise `rows`-shaped and needs only the
   `Card` icon-art variant + `dim`, so if those land in pass 2 it can ride along. 50 and 51 stay
   in pass 3 (`LiveChannelCard`, `ChannelRow`, `viewAll`).

## 5. Per-frame component matrix

| | 40 smart home | 42 NAS library | 50 live rows | 51 live group |
| --- | --- | --- | --- | --- |
| `Caption` | ✓ | ✓ | ✓ | ✓ |
| `TopBar` | ✓ | ✓ | ✓ | — (`bare`) |
| `PageHead` | — | ✓ (title + spec tag + summary) | — | ✓ (caps + title) |
| `Row` / `RowHead` | ✓ ×3 (+`specTag` on the smart-home row) | ✓ ×2 (+path `specTag` on both) | ✓ ×3 (+`specTag` on Favourites) | — |
| `Card` poster | ✓ ×4, ✓ ×4 (bars on the first row) | ✓ ×5, ✓ ×3 | — | — |
| `Card` icon art (`smart-home`) | ✓ ×8 (2 dimmed, 5 with a status line) | — | — | — |
| `LiveChannelCard` | — | — | ✓ ×4, ✓ ×3, ✓ ×4 (1 `noEpg`) | — |
| `viewAll` card | — | — | ✓ ×3 | — |
| `ChannelRow` | — | — | — | ✓ ×5 (1 with no EPG) |
| `FocusRing` + `flag` | ✓ tile | ✓ tile | ✓ tile (flag top-right) | ✓ whole row (flag above) |
| `ProgressBar` | ✓ ×4 (`card`) | — | ✓ ×10 (`card`) | ✓ ×4 (`live`) |
| `Hint` | — | ✓ | — | ✓ |
| `Dialog` / `Keypad` / `Poster` / `ListItem` | — | — | — | — |

## 6. What was checked on this branch

- `node scripts/export.mjs 51-live-channels 53-live-playing`, with the two views
temporarily mapped in `views/index.js` for the run and that file reverted afterwards
(no diff to the shared file):
  `51-live-channels differing pixels 0 of 2073600, max channel delta 0` and
  `53-live-playing differing pixels 0 of 2073600, max channel delta 0`.
- `node scripts/export.mjs 01-home` still prints 0 differing pixels, so the new view
and component files change nothing for a frame that does not use them.
- Every caption string, row title, `meta`, spec tag, card title / sub, channel number, time
  range and progress value in `40/42/50/51/53-*.html` is present in its fixture; card counts
  per row match (4/4/8, 5/3, 5/4/5, 5).
- `id` equals the file base name; every `art` resolves in `assets.js`; no hex colour, `px` or
  `rem` in any fixture, and no colour / size / radius in either view or component —
  `ChannelRow` and `LivePlayer` only emit class names `live.css` already owns.
