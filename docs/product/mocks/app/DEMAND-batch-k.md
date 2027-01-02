# Batch k — `player` (33, 35, 36) + `album` (34)

Family owner per `API.md` §9. Branch `design/mocks-react/k`, based on
`origin/design/screens-2` @ `d8f40cf`.

## Files this branch adds

New files only — no shared file touched (`views/index.js`, `registry.js`,
`assets.js`, `sheets.js`, `main.jsx`, `mock.css`, `components/*.jsx` are all
unchanged).

| file | what |
| --- | --- |
| `src/views/PlayerView.jsx` | view `player` — 33, 35, 36 |
| `src/views/AlbumView.jsx` | view `album` — 34 |
| `src/components/player/PlayerBar.jsx` | head + seek row + transport (`pl-ui`) |
| `src/components/player/ControlButton.jsx` | one `.ctl` button |
| `src/components/player/TrackPill.jsx` | one `.chip.pl-chip` capsule |
| `src/components/player/TrackListOverlay.jsx` | `.pl-list.t-panel` (35, 36) |
| `src/components/player/AlbumTracks.jsx` | sleeve + head + track rows (34) |
| `src/components/player/icons.jsx` | `chevron-left`, `seek-back`, `pause`, `seek-forward` |
| `src/fixtures/33-player.js`, `34-album-tracks.js`, `35-player-subtitles.js`, `36-player-audio.js` | one fixture per frame |
| `src/fixtures/shared/player-session.js` | the playback session 33/35/36 share |

No new stylesheet: the four HTML frames link `mock.css` + `media-playback.css`,
and `media-playback.css` is already in `sheets.js`, so `sheets:
['media-playback']` brings every player and album rule with it. The views
reproduce the frames' own class names, which is why no view carries a colour,
font size, radius or geometry number.

## Acceptance numbers

`node scripts/export.mjs 33-player 34-album-tracks 35-player-subtitles 36-player-audio`
at this branch with the two view registrations below applied locally (then
reverted, not in the branch):

```
33-player              differing pixels 0 of 2073600, max channel delta 0
34-album-tracks        differing pixels 0 of 2073600, max channel delta 0
35-player-subtitles    differing pixels 0 of 2073600, max channel delta 0
36-player-audio        differing pixels 0 of 2073600, max channel delta 0
01-home                differing pixels 0 of 2073600, max channel delta 0
```

## The one shared-file change still needed: view registration

`src/views/index.js` at `d8f40cf` is still the hardcoded map — the §9
`./*.jsx` glob has not landed. My two views default-export the component and are
named for the §3 views (`PlayerView.jsx` → `player`, `AlbumView.jsx` → `album`).
Until the writer lands the glob or these two entries, all four frames render
`App`'s "names view …" message:

```js
import PlayerView from './PlayerView.jsx';
import AlbumView from './AlbumView.jsx';
// VIEWS: { rows: RowsView, player: PlayerView, album: AlbumView }
```

The numbers above were measured with exactly that edit applied in the worktree.

## Findings for the writer / design line

1. **TrackPill must be one text node.** Rendering the pill caption as
`{heading} · {label}` in JSX (three text nodes) shifted the label's kerning:
142 differing pixels in a 25×16 box at x 752..776, y 894..909 on all three
player frames. Building the caption string first (`${`heading`} · ${`label`}`)
removes it. Worth remembering for any label with a separator.
2. **`ProgressBar kind: 'player'`** is not in `ProgressBar.jsx` at `d8f40cf` and
is not mine to edit, so `PlayerBar` draws the seek row with the frames' own
`.track` markup (an inline width from the fixture's `progress: 18`). Switching
to `<ProgressBar kind="player">` later is a no-op visually if it emits
`<span class="track"><i style="width: …%"/></span>` — the geometry lives in
`media-playback.css .track`.
3. **Tile crop (34)** is the frame's own `<img class="tilecrop" style="--tx:0">`
inside `.tl-art`; `.tilecrop` and `.tl-art img` in `media-playback.css` do the
scale(6) crop. If batch j's `ThumbTile` lands, `AlbumTracks` can switch to it
with no visual change.
4. **Focus shape.** My fixtures and views use §8 **A1**: `focus: true` plus
sibling `flag: 'Focus'` on the element that draws it (play/pause in 33, the
selected option in 35/36, track 3 in 34). Note `src/fixtures/01-home.js` at
`d8f40cf` still carries the withdrawn `focus: { id, flag }` object (batch a's
to switch back) — nothing of mine depends on it.
5. **`player-session.js` stays in `fixtures/shared/`.** `registry.js` at
`d8f40cf` still maps `module.default.id`, so a flat non-frame module in
`fixtures/` blanks the index and every frame (reproduced at `1e6c146`). §8 A4
sanctions `fixtures/shared/` and the glob does not cross a `/`. When the
`module.default?.id` guard lands, flattening is one `git mv` plus three imports.
6. **34 is in this family.** Restored from `f773bb6` and adapted to A1; the
fixture and `AlbumTracks` are the ones measured above.

## What the fixtures hand the views

`player` (33/35/36) — `screen`:

```js
{
  still: 'artwork/the-last-of-us.jpg',   // full-bleed still, the 12.0 · 5 picture
  title: 'The Last of Us', episode: 'S1 · E3',
  elapsed: '0:24:10', remaining: '-1:52:04', progress: 18,
  controls: [
    { id: 'back', glyph: 'chevron-left', label: 'Back' },
    { id: 'seek-back', glyph: 'seek-back', label: '10s' },
    { id: 'play-pause', glyph: 'pause', size: 'lg' },      // 33: focus: true, flag: 'Focus'
    { id: 'seek-forward', glyph: 'seek-forward', label: '30s' },
  ],
  pills: [{ id: 'subtitles', trackId: 'subtitles' }, { id: 'audio', trackId: 'audio' }],
  tracks: {
    subtitles: { heading: 'Subtitles', options: [
      { id: 'off', label: 'Off' },
      { id: 'english', label: 'English', selected: true },       // 35: focus: true, flag: 'Focus'
      { id: 'chinese', label: 'Chinese' } ] },
    audio: { heading: 'Audio', options: [
      { id: 'english-2-0', label: 'English 2.0' },
      { id: 'english-5-1', label: 'English 5.1', selected: true },  // 36: focus: true, flag: 'Focus'
      { id: 'japanese-5-1', label: 'Japanese 5.1' } ] },
  },
  openTrackList: null,   // 33; 35: 'subtitles'; 36: 'audio'
}
```

`album` (34) — `screen`:

```js
{
  variant: 'music',
  topBar: { wordmark: 'Station', search: {}, settings: {}, net: { online: true }, clock: '21:15' },
  album: {
    caps: 'Album', title: 'Low Horizon',
    subtitle: 'Ilsa Vane · 2021 · 9 tracks · 37 min',
    cover: { art: 'wallpapers/original-5.jpg', tile: 0 },
    tracks: [
      { id: 'low-horizon', number: 1, title: 'Low Horizon', duration: '4:12', current: true, tag: 'Now playing' },
      // … 9 rows; row 3 carries focus: true, flag: 'Focus'
    ],
  },
}
```

Pill captions derive from `tracks[]` (`Subtitles · English`, `Audio · English
5.1`), so the selection text has one source. No colour, font size, radius or
geometry number in any fixture — the only numbers are content (`progress: 18`,
`tile: 0`, track ordinals).

## Layer order (load-bearing)

`stage` → `pl-shade` → `pl-list` (35/36) → `pl-ui`, with the caption strip
(`z-index: 30`) above all. `PlayerView` renders them in that order so the DOM
matches the frames; `Stage` is the full-bleed still, `pl-shade` is the 560 px
bottom scrim (the documented higher-alpha use of `--scrim`'s colour), and the bar
clears the caption strip at bottom 120 / 88 px sides.

## Verification

- `node scripts/export.mjs` on the four frames: 0 differing pixels each (above),
and `01-home` still 0.
- `npm run build` clean; no colour / font-size / radius literal in any of my
files (grep of `src/components/player`, `src/views/PlayerView.jsx`,
`src/views/AlbumView.jsx` and the fixtures).
- Fixture captions and `documentTitle` equal the HTML frames' verbatim.
- `src/views/index.js` reverted to the base version after measuring — the branch
adds new files only.
