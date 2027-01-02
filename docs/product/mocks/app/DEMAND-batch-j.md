# Batch j - `photos` (30), `music` (31), `nowPlaying` (32)

Family owner for the three media views under API.md §9. Rebased onto
`origin/design/screens-2` @ `3c865fa` (registration by file, `9466a8d`; the
22-videos-empty port, `aa7c6d5`). New files only - no shared file edited.

## 1. What this branch adds

Views (the glob in `views/index.js` registers `<Name>View.jsx` under `<name>`,
so the fixture's `view` words are `photos`, `music`, `nowPlaying`; each file
default-exports its component):

| File | Frame | Shape |
| --- | --- | --- |
| `src/views/PhotosView.jsx` | 30 | top bar, `.caps` kicker, album row head, 3-column photo flow |
| `src/views/MusicView.jsx` | 31 | top bar, two rows (albums, artists) of sleeve cards |
| `src/views/NowPlayingView.jsx` | 32 | top bar, `.np` page: hero cover, body, queue panel |

Family components under `src/components/media/`:

| File | What it is |
| --- | --- |
| `ThumbTile.jsx` | the artwork image: a plain covering `<img>` for a real photo, or the wallpaper-sheet tile crop (`img.tilecrop`, `--tx` = sheet column). The `--cy` offsets are **not** chosen here - each box shape takes its own value from the linked sheet. |
| `PhotoGrid.jsx` | `.photo-grid` + one `.photo` per tile; maps the photo's own `aspect` (`4:3` / `3:2` / `16:9`) to the sheet's `.r43/.r32/.r169` box class; the focused tile draws the large bracket + Focus pill with `z-index: 5`. |
| `MusicCard.jsx` | Card's anatomy (`.card`, optional `.tile`, brackets, `.art`, `.title`, `.sub`) with a `ThumbTile` sleeve. Shared `Card` is frozen and its art is a plain `<img>`, so the crop variant lives in this family. `tile: true` keeps the `.tile` wrapper where the frame draws one without focus (the artist cards). |
| `Cover.jsx` | the 440x440 `.np-cover` hero sleeve on 32. |
| `ControlButton.jsx` | the round `.ctl` / `.ctl.lg` transport button, small bracket + Focus pill under the circle. |
| `TrackProgress.jsx` | the `.np-progress` row: elapsed, `.track` fill, duration. Value comes from the fixture (38), never from the timestamps. |
| `QueueRow.jsx` | one `.q-row` in the queue panel: name + serif duration, hairline divider, last row borderless. |
| `icons.jsx` | the three transport glyphs, exact paths from 32: `PreviousIcon` `M6 5h2.8v14H6zM20 5v14L9 12z`, `PauseIcon` `M7 5h4v14H7zM13 5h4v14h-4z`, `NextIcon` `M4 5v14l11-7zM15.6 5h2.8v14h-2.8z` (`viewBox 0 0 24 24`, filled, no stroke) + `CONTROL_GLYPHS` map. Kept in the family file; nothing added to shared `icons.jsx`. |

No new stylesheet: every rule these three views need is already in
`docs/product/mocks/media-playback.css`, which the fixtures link through
`sheets: ['media-playback']`. The views emit the frames' own class names and
the sheet does the work.

## 2. Fixtures

`src/fixtures/30-photos.js`, `31-music.js`, `32-now-playing.js` - flat, default
export, `01-home.js` shape, `focus: { id, flag }` per API.md A1
(`summer-2024/photo-2`, `albums/album-low-horizon`, `control:pause`).

No colour, font size, radius or CSS-owned geometry number: the numbers in them
are counts (`42`, `9`, `6`), the progress percent (`38`), timestamps, sheet
columns (`sheetTile` 0-5) and the photo's own aspect (`4:3` / `16:9` / `3:2`).

`22-videos-empty` is not on this branch: it was ported by the stage-0 writer in
`aa7c6d5` (`VideosEmptyView` + `EmptyPanel`), and the rebase took that version.
`34-album-tracks` belongs to batch k.

## 3. Numbers

`node scripts/export.mjs 30-photos 31-music 32-now-playing` (Chrome headless,
1920x1080, `c65c88a` reference PNGs):

- `30-photos` differing pixels 0 of 2073600, max channel delta 0
- `31-music` differing pixels 0 of 2073600, max channel delta 0
- `32-now-playing` differing pixels 0 of 2073600, max channel delta 0

Four runs of the three-frame command: three clean, one showed a one-off
`30-photos` diff (`box x 98..645 y 236..646`, deltas 1-3 over the photo grid)
that did not reproduce on the next three runs. That box is the image region, not
type: `main.jsx` awaits the fonts before the shot, but nothing awaits the
artwork images, so a cold decode can race the `--virtual-time-budget=4000`
snapshot. Worth a `document.images` wait in the initial render if it recurs in
the gate (shared file, stage-0 writer's call).

## 4. Traps kept intact

1. **Row-head spec pill has two placements, both in the sheets.** `media.css`
   (22) sets `.row-head .spec-tag { position: static }`; `media-playback.css`
   (30/31/32) sets `.row-head { position: relative; width: fit-content }` and
   `.row-head .spec-tag { left: 100%; right: auto; top: 4px; margin-left: 20px }`.
   `RowHead` only emits the span; nothing in the family overrides it.
2. **Tile-crop offsets are per CSS context, not per aspect.**
   `.r43/.r32/.r169 { --cy: -13.9% / -15.1% / -16.7% }` on photos, while
   `.screen.music .art, .np-cover { --cy: -10.2% }` on 31/32 - including the
   **300x156 artist box**, where `.card .art.artist` wins the height but keeps
   the square -10.2% offset. `ThumbTile` deliberately does not compute the
   offset; it writes only `--tx`, and the box class/ancestor decides `--cy`.
3. **The 38 % bar is a literal from the fixture.** 1:12 of 3:08 is 38.3 %;
   `TrackProgress` takes `value` and writes it as the fill width.
4. **`.caps` is 20 px** (`mock.css` overrides `speed.css`'s 15 px); 31 has no
   kicker, 30 has one, 32 has two (body + queue panel).
5. **Card `.tile` parity on 31**: the frame wraps every artist's art in `.tile`
   and leaves album cards 2-5 bare - `MusicCard` takes `tile: true` on the
   artists only.
6. **`.screen.photos .row { margin-top: 4px }`** rides on the frame's `photos`
   variant.

## 5. Open items

None for this family. The two asks from the previous round are settled:
registration now happens by view file name (`9466a8d`), and `22-videos-empty` is
the writer's (`aa7c6d5`).
