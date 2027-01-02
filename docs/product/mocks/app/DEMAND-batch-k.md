# Batch k — player frames 33, 35, 36 (fixtures + pass-3 notes)

Branch `design/mocks-react/k`, rebased on `origin/design/screens-2` @ `1e6c146`
(frozen `API.md` §1–§7). `origin/design/screens-2` has since moved one commit to
`eda0614`, which adds §8 adjudications to `API.md` and nothing else; this branch
sits on `1e6c146` as instructed, so re-basing onto `eda0614` is a fast-forward
with no content change.

Data-only fixtures + the exact values the pass-3 writer needs to reproduce
33/35/36 pixel for pixel. No component code, no shared file touched, no design
value changed.

## Frames and fixtures

| frame | view | fixture | caption |
| --- | --- | --- | --- |
| 33-player | `player` | `app/src/fixtures/33-player.js` | `v0.2 · 33` Player |
| 35-player-subtitles | `player` | `app/src/fixtures/35-player-subtitles.js` | `v0.2 · 35` Player — subtitles |
| 36-player-audio | `player` | `app/src/fixtures/36-player-audio.js` | `v0.2 · 36` Player — audio |
| (shared) | — | `app/src/fixtures/shared/player-session.js` | — |

All three: `view: 'player'`, `sheets: ['media-playback']` (the HTML frames link
mock.css then media-playback.css), `caption` and `documentTitle` verbatim from
the HTML, asset tail `artwork/the-last-of-us.jpg`. No colour, font size, radius
or geometry number in fixture data — the only numbers are content
(`progress: 18` fill percent, four controls, `still`'s artwork).

**`34-album-tracks`** was reassigned to batch j in the design mapping. Batch k
had a complete, validated 34 fixture (51 lines: top bar, album head, tile-crop
cover, 9 track rows, current + `Now playing`, focus on track 3). It is removed
from this branch tip per the step-1 file list and is recoverable in one command
from commit `f773bb6`:

    git show f773bb6:docs/product/mocks/app/src/fixtures/34-album-tracks.js

Say the word if ownership should come back to k. The geometry batch k worked out
for 34 (track row 68 px, ordinal 40 px, flag gap 18, `AlbumTracks` / `ThumbTile`)
is in the reference section at the bottom.

## Shape of `screen` for the `player` view

`API.md` §3 names the `player` view and §4 the components, but not the fixture
fields inside `screen`. This is what the three fixtures now hand the view — write
it against this, or tell me the shape you want and I will change the fixtures:

    screen: {
      still: 'artwork/the-last-of-us.jpg',   // full-bleed still, the 12.0 · 5 picture
      title: 'The Last of Us',
      episode: 'S1 · E3',
      elapsed: '0:24:10',
      remaining: '-1:52:04',
      progress: 18,                           // ProgressBar kind: 'player'
      controls: [                             // ControlButton props, left to right
        { id: 'back', glyph: 'chevron-left', label: 'Back' },
        { id: 'seek-back', glyph: 'seek-back', label: '10s' },
        { id: 'play-pause', glyph: 'pause', size: 'lg' },          // 33 adds focus: true, flag: 'Focus'
        { id: 'seek-forward', glyph: 'seek-forward', label: '30s' },
      ],
      pills: [                                // TrackPill props; label = `${heading} · ${selected option}`
        { id: 'subtitles', trackId: 'subtitles' },
        { id: 'audio', trackId: 'audio' },
      ],
      tracks: {
        subtitles: {
          heading: 'Subtitles',
          options: [
            { id: 'off', label: 'Off' },
            { id: 'english', label: 'English', selected: true },   // 35 adds focus: true, flag: 'Focus'
            { id: 'chinese', label: 'Chinese' },
          ],
        },
        audio: {
          heading: 'Audio',
          options: [
            { id: 'english-2-0', label: 'English 2.0' },
            { id: 'english-5-1', label: 'English 5.1', selected: true },  // 36 adds focus: true, flag: 'Focus'
            { id: 'japanese-5-1', label: 'Japanese 5.1' },
          ],
        },
      },
      openTrackList: null,      // 33; 35: 'subtitles'; 36: 'audio' — TrackListOverlay open
    }

Pill captions are derived (`Subtitles · English`, `Audio · English 5.1`) so the
text lives in `tracks[]` only. Focus follows adjudication A1: `focus: true` +
sibling `flag: 'Focus'` on the element that draws it — the play/pause control in
33, the selected option in 35/36. No frame-level focus pointer.

## Re-raised against API.md

### R1 — A4: `player-session.js` in `fixtures/` breaks the registry until the guard lands

You asked for `player-session.js` flat in `app/src/fixtures/`. `registry.js` at
`1e6c146` still maps `module.default.id` over `import.meta.glob('./fixtures/*.js')`,
and A4's `module.default?.id` guard is **not in the code yet** (neither at
`1e6c146` nor at `eda0614`). Reproduced on this tree: moved the file flat,
updated the three imports, `npm run build` succeeded, then headless Chrome on the
built `dist/index.html` gave an **empty `#root` for the index and for
`?frame=01-home`** — every frame blank, not just mine.

So the file stays at `src/fixtures/shared/player-session.js` (A4 sanctions
`fixtures/shared/`, and the glob does not cross a `/`), and the branch works
today. The moment the writer lands the guard, moving it flat is a two-line change
(one `git mv`, three imports) — tell me and I will do it in the same commit as
the pass-3 fixture adaptation.

### R2 — A5: glyphs this batch needs (4 ids, exact paths)

The frames' own inline SVGs, `viewBox="0 0 24 24"`, **no `width`/`height`
attributes** (CSS sizes them: `.ctl > .ico` 38×38, `.ctl.lg > .ico` 46×46):

| id | path `d` | paint |
| --- | --- | --- |
| `chevron-left` | `M14 5l-7 7 7 7` | `fill: none; stroke: currentColor; stroke-width: 2.2; stroke-linecap: round; stroke-linejoin: round` |
| `seek-back` | `M11 5v14L3 12zM21 5v14l-8-7z` | `fill: currentColor; stroke: none` |
| `pause` | `M7 5h4v14H7zM13 5h4v14h-4z` | `fill: currentColor; stroke: none` |
| `seek-forward` | `M13 5v14l8-7zM3 5v14l8-7z` | `fill: currentColor; stroke: none` |

`chevron-left` is the one outline glyph in the frames (`.ico.line`); the other
three are solid. The dual-triangle `seek-*` glyphs are the frames' own, not a
unicode skip icon.

### R3 — A1 with a shared session

33/35/36 share one session, so "focus is data on the element" cannot live in
`player-session.js`. Each fixture spreads the session and maps focus onto the one
element (`session.controls.map(...)` in 33, `options.map(...)` in 35/36) — data
shaping, no markup, no sizes. If the writer would rather have three fully
self-contained fixtures, say so and I will inline the ~45 lines per file in the
pass-3 commit.

### R4 — §4 `ProgressBar kind: 'player'`

Confirmed it covers the seek track; geometry it must keep: flex 1, **height 8**,
pill radius, `--track-bg` with the accent fill pill-radius, and the two serif
`tabular-nums` times **outside** the bar on either side (26 px, gap 24, elapsed
`--ink`, remaining `--ink-2`, leading minus part of the string). Deferred defect
B applies: the fill is a token that is `var(--accent)` today.

### R5 — flag placements stay host props (§2), gaps the host CSS must reproduce

- `ControlButton` (focused): flag below, `left: 50%; top: 100%; margin-top: 14px; translateX(-50%)`.
- `TrackListOverlay` option (focused): flag right, `left: 100%; top: 50%; translateY(-50%); margin-left: 16px`.
- (34, if it returns to k) `AlbumTracks` row: flag right with **margin-left 18** — 18 vs 16 is in the frames, not a typo.

Brackets on all three are the small `.bk` (15 px arms at −8 px offsets); none of
33/35/36 uses `.bk-lg`.

## Geometry the writer needs for pass 3 (do not normalise)

Everything below is copied from `mock.css` / `media-playback.css`; the four
frames carry no new colour, size or radius.

**Player chrome (33/35/36)**
- DOM order is load-bearing: `stage` < `pl-shade` < `pl-list` (35/36) < `pl-ui`, caption strip (`z-index: 30`, height 54) above all.
- `stage`: absolute inset 0; image 100 %×100 % `object-fit: cover`. No top bar.
- `pl-shade`: absolute, left/right 0, bottom 0, height **560**; `linear-gradient(0deg, rgba(11,12,12,0.92) 0%, rgba(11,12,12,0.88) 62%, rgba(11,12,12,0) 100%)` — the documented higher-alpha use of `--scrim`'s colour.
- `pl-ui`: absolute, left/right **88**, bottom **120** (clears the caption strip for the flag under the pause button).

**Player bar**
- `pl-head`: flex, baseline, gap 18. Name: Instrument Sans 500, 44 px, −0.02em, `--ink`, `text-shadow: 0 1px 12px rgba(0,0,0,.6)`. Episode: label font 24 px, weight **450**, `--ink-2`.
- `pl-progress`: flex, centered, gap 24, margin-top 26 (see R4).
- `pl-controls`: flex, centered, gap 24, margin-top 28.

**ControlButton (`.ctl`)**
- 96×96, large 116×116; pill radius; `--chip-bg`; 1 px `--border`; `--ink`; flex column, centered, gap 5.
- glyph 38×38 (large 46×46); optional label (`.num`): label font 500, 20 px, line-height 1 — present on `Back` / `10s` / `30s`, absent on the large play/pause.
- Focus wraps the **square** 116×116 box, not the circle; `.bk` 15 px at −8 px; flag per R5.

**TrackPill (`.chip.pl-chip`)**
- On `.chip` (label font **450**, pill radius, 1 px `--border`, `--chip-bg`): font-size **22 px**, padding **14 px 26 px**, colour `--ink` (base `.chip` is 14.5 px, 8×18, `--ink-2`).
- Group `pl-tracks`: flex, centered, gap 18, **margin-left 34** from the transport.
- No focus state is drawn on either pill in 33/35/36.

**TrackListOverlay (`.pl-list.t-panel`)**
- `.t-panel`: `--panel`, 20 px blur, 1 px `--panel-border`, radius 18. Absolute, left 88, **bottom 470**, width 460, padding 22 / 22 / 18.
- heading (`.caps`): block, padding `0 8 px 12 px`; 20 px (mock.css `.caps` override), label font 450, `--ink-3`, sentence case.
- option (`.pl-opt`): height **64**, padding `0 20 px`, radius 10, Instrument Sans 24 px 500, `--ink-2`; 4 px gap between rows.
  - selected (`on`): `--ink` + 8 px accent dot before the label, margin-right 12.
  - focused: background `--quiet-hover`, `--ink`, `.bk` brackets at −8 px, `z-index: 5`, flag per R5.
- No border between rows (unlike 34's track rows) and no duration column.

**Text shadows** — only `0 1px 12px rgba(0,0,0,.6)` on `.pl-name`; the list
heading and options have none; TopBar text is 34's concern.

## 34-album-tracks — geometry batch k worked out (for j or for a reassignment)

- `screen.variant: 'music'` (`.screen.music`), standard `TopBar` (`wordmark`, `search`, `settings`, `net: { online: true }`, `clock: '21:15'`).
- `tl`: margin-top 10, flex, gap 44, align flex-start; `tl-art` 300×300, radius 12; `tl-body` flex 1.
- `caps` → `page-title` (margin 8 px 0 6 px, Instrument Sans 500, 52 px, −0.03em) → subtitle line (margin-top 4, 34 px, `--ink-2`, serif, `text-shadow: 0 1px 12px rgba(0,0,0,.6)` — `.np-artist` is not scoped to `.np`; the title and caps carry no shadow).
- `tl-rows` has **no CSS rule** in mock.css / media-playback.css — rows stack under the subtitle.
- track row: height **68**, padding `0 22 px`, gap 22, border-bottom 1 px `--border`, Instrument Sans 25 px 500, `--ink`; ordinal width **40**, label font 19 px **450**, `--ink-3` (accent when playing); duration pushed right, serif 22 px, `--ink-3`; current row = accent ordinal + static `Now playing` pill, margin-left 18; focused row `z-index: 5`, flag gap 18.
- cover is a tile crop (`ThumbTile`) of `/wallpapers/original-5.jpg`: scale(6), origin `calc(--tx * 20%) 0`, `--tx: 0`, `--cy` 0 (`.tl-art` is not `.art`).

## Verified / not verified

Verified on this branch at `1e6c146`:
- fixtures import as ES modules; `documentTitle` and `caption { tag, num, name, note }` equal the three HTML frames' `<title>` / `.caption` text verbatim (script).
- focus is on exactly one element per frame (`play-pause` in 33; `english` in 35; `english-5-1` in 36), flag text `Focus`, bar unfocused whenever a list is open.
- `npm ci` then `npm run build` succeeds; headless Chrome lists `33-player`, `35-player-subtitles`, `36-player-audio` in the index (plus `01-home`), `fixtures/shared/` is not registered, `?frame=01-home` unchanged, and `?frame=33-player` renders the expected "names view 'player', which src/views/index.js does not have" message.
- flat `player-session.js` fails as described in R1 (reverted).

Not run: `node scripts/export.mjs` / pixel diff for 33/35/36 — the `player` view
does not exist yet. Waiting for pass 3's sha.
