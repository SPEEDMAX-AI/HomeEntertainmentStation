# Batch `l` — demand list against the frozen API (frames 40, 42, 50, 51, 53)

**Status (API.md §9, family ownership).** All five frames batch l is responsible
for export at **0 differing pixels** on `origin/design/screens-2` @ `26cfc72`, the
integration tip (registration by file + shared backlog + the live bar, with the other
families merged). Batch l owns `liveGroup` (51) and
`livePlaying` (53); 40, 42 and 50 ride
on the writer's `Card` icon-art variant, `rows` `page` / `hint` and `Hint` /
`PageTitle`, and needed no shared edit.

```
node scripts/export.mjs 40-smart-home 42-nas-library 50-live-rows 51-live-channels 53-live-playing
40-smart-home    differing pixels 0 of 2073600, max channel delta 0
42-nas-library   differing pixels 0 of 2073600, max channel delta 0
50-live-rows     differing pixels 0 of 2073600, max channel delta 0
51-live-channels differing pixels 0 of 2073600, max channel delta 0
53-live-playing  differing pixels 0 of 2073600, max channel delta 0
```

| what batch l ships | file |
| --- | --- |
| `liveGroup` view | `src/views/LiveGroupView.jsx` |
| `livePlaying` view | `src/views/LivePlayingView.jsx` |
| `ChannelRow` (51) | `src/components/live/ChannelRow.jsx` |
| `LivePlayer` (53) | `src/components/live/LivePlayer.jsx` |
| fixtures | `src/fixtures/40,42,50,51,53-*.js` |

No new stylesheet and no glyph of its own: both live frames link `live.css` from
`sheets`, which already owns `.lv-ch` / `.lv-shade` / `.lv-on-air` / `.lv-strip`.
`LiveGroupView` reuses the shared `PageTitle` and `Hint`, `ChannelRow` the shared
`ProgressBar kind: 'live'`, and `ChannelRow` and `Card` take focus the same way,
`focus: { id, flag }` (API §8 A1).

---

Base: `origin/design/screens-2` @ `26cfc72`, the integration tip. The branch carries
batch l's files only: the writer's export retry (`stage0` `9558a4a`) is not in
`screens-2` yet and was dropped in the rebase rather than carried on a worker branch,
and the tip's placeholder `53-live-playing.js` (`screen.live`) is replaced by batch
l's, which `LivePlayingView` reads. Fixtures on the frozen contract:

| frame | fixture | `view` | `sheets` | screen variant | owner / state |
| --- | --- | --- | --- | --- | --- |
| 40 smart home row | `src/fixtures/40-smart-home.js` | `rows` | `smart-home` | — | 0 diff |
| 42 NAS library | `src/fixtures/42-nas-library.js` | `rows` + `screen.page` + `screen.hint` | `smart-home` | — | 0 diff |
| 50 live rows | `src/fixtures/50-live-rows.js` | `rows` | `live` | `live-home` | 0 diff |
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
| `live-tv` | 50 ×11 | `<svg class="lv-ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="5" width="18" height="12" rx="2"/><path d="M8.5 20h7M12 17v3"/></svg>` |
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

## 4. Settled by the frozen API and the landed backlog — and what is left

All six items raised at the freeze are answered by the landed code, and every one of
my five frames exports at 0 diff:

1. **40's offline / unavailable readback** — `dim: 'offline' | 'unavailable'` →
   `.card.offline` / `.card.unavail` (not `inert`, which stays the cached-card class).
2. **50's no-EPG switch** — `noEpg: true` → `.no-epg`, no `.prog`, `--ink-3` second line.
3. **Family token on 40's scenes** — not needed: `icon` alone picks `.art.sh-art` + `.ico`.
4. **viewAll chevron** — drawn by the variant; the fixture passes no `icon`.
5. **`RowHead`'s `specTag`** — landed since `a606ea5`.
6. **42's pass** — it is `rows` + `screen.page` + `screen.hint` on this base and exports
   at 0 diff through `PageTitle` / `Hint`, so it ships with the rows view.

Nothing is open against the API any more:

- **`ProgressBar kind: 'live'`** landed with the live bar (`0103b7e` / `3c865fa`) — `ChannelRow` now renders the
  shared `ProgressBar` with `kind: 'live'` and carries no bar markup of its own. The
  sheet's fill reads `--progress-fill`, so the deferred B look is one token edit for
  every bar on every frame.
- **`focus: { id, flag }`** is what API §8 A1 says on `d575b20` and later ("there is
  no standalone `flag` prop") and what `Card`, `rows.jsx` and `01-home.js` implement.
  An earlier copy of A1 said the object form was withdrawn; that was the pre-A1 text
  and no longer applies. My four row fixtures were written to that older text and now
  use the object form like everyone else; 51's `ChannelRow` takes the same shape.

Also worth recording: the live channel glyph id is **`live-tv`**, not `tv` — `tv` is
the device row glyph the settings frames use and the two SVGs differ (stroke-width 1.6
vs 1.8, rect 3/5/18/12 vs 2.5/5/19/12.5). 50's fixture uses `live-tv`.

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

- On `origin/design/screens-2` @ `26cfc72`, no shared edit, nothing temporary:

  ```
  node scripts/export.mjs                       # every fixture in the tree
  01-home-offline   differing pixels 0 of 2073600, max channel delta 0
  01-home           differing pixels 0 of 2073600, max channel delta 0
  02-same-title     differing pixels 0 of 2073600, max channel delta 0
  03-no-sources     differing pixels 0 of 2073600, max channel delta 0
  04-game-states    differing pixels 0 of 2073600, max channel delta 0
  22-videos-empty   differing pixels 0 of 2073600, max channel delta 0
  40-smart-home     differing pixels 0 of 2073600, max channel delta 0
  42-nas-library    differing pixels 0 of 2073600, max channel delta 0
  50-live-rows      differing pixels 0 of 2073600, max channel delta 0
  51-live-channels  differing pixels 0 of 2073600, max channel delta 0
  53-live-playing   differing pixels 0 of 2073600, max channel delta 0
  11 of 11 frames identical to their reference PNG
  ```

  Reproduced as the full set twice in a row, and 51 / 53 / 40 re-run on their own after
  the ProgressBar `kind: 'live'` swap.

- **The one flake seen, and its fix.** In the first full-set run of that day,
  `40-smart-home` came back `differing pixels 62 of 2073600, max channel delta 4`, box
  `x 98..397 y 204..359` — the first poster art of *Continue watching*, i.e. an image
  render, not a component. The writer reproduced it (one full-set run in five, the
  flaking frame moving between runs, always ≤ 4/255 inside a poster art box) and it is
  a rasteriser flake in the documented Chrome command. `export.mjs` at `9558a4a` now
  renders a differing frame again — up to three attempts — before calling it a
  regression, and prints the retry instead of swallowing it; a deterministic diff
  still fails three times and exits 1. A frame that fails three times is real.
- Every caption string, row title, `meta`, spec tag, card title / sub, channel number,
  time range and progress value in `40/42/50/51/53-*.html` is present in its fixture;
  card counts per row match (4/4/8, 5/3, 5/4/5, 5).
- `id` equals the file base name; every `art` resolves in `assets.js`; no hex colour,
  `px` or `rem` in any fixture, and no colour / size / radius in either view or
  component — `ChannelRow` and `LivePlayer` only emit class names `live.css` owns,
  `LiveGroupView` reuses the shared `PageTitle` and `Hint`, and `ChannelRow` the shared
  `ProgressBar`.
- `git diff 26cfc72..HEAD` touches only batch l's own files: the five fixtures, the two
  view files, `components/live/` and this document.
