# Batch i — pass 3: `videos` (22), `item-detail` (21), `wall` (20)

Base: `origin/design/screens-2` @ `d8f40cf` (API.md §9). Owner of this family per §9:
`src/views/VideoListView.jsx` + `src/views/DetailView.jsx` + `src/components/detail/**` +
fixtures `22-videos`, `21-item-detail`, `20-poster-wall`. **113 moved to batch h** (`pinPage`,
112/113) — my `113-pin-confirm.js` is removed from this branch (its last version is in `c6dc36e`).
New files only: no shared file is edited, and no colour, font size or radius literal appears in a
view, component or fixture.

## What landed

| File | Role |
| --- | --- |
| `src/views/DetailView.jsx` | the `item-detail` view: backdrop screen, poster, hero (title/meta/overview), primary action, season chips, episode list, rail |
| `src/views/VideoListView.jsx` | the `videos` view: top bar, row head, the `vlist` of video rows |
| `src/components/detail/ActionButton.jsx` | `.btn.btn-primary.hit` + small brackets + flag (Dialog's action shape) |
| `src/components/detail/Chip.jsx` | `.chip` / `.chip.active` season option |
| `src/components/detail/EpisodeRow.jsx` | `.ep` episode row (index, title, optional bar, duration) |
| `src/components/detail/Rail.jsx` | `.rail.t-panel` with caps heading + spec-tag and ordered blocks |
| `src/components/detail/VersionRow.jsx` | `.ver` / `.ver.default` + accent dot + `<small>` detail |
| `src/components/detail/VideoRow.jsx` | `.vrow` video row (thumb crop, title, sub, bar, duration, focus) |
| `src/fixtures/21-item-detail.js` | `view: 'item-detail'`, `focus: { id, flag }` (A1 final), `specTag` |
| `src/fixtures/22-videos.js` | `view: 'videos'`, `focus: { id, flag }`, `container: 'vlist'` |
| `src/fixtures/20-poster-wall.js` | `view: 'rows'`, `container: 'wall'`, `focus: { id, flag }` |

**No new CSS.** Every class the three frames draw already lives in `media.css`, `mock.css` and
`speed.css` (`.detail*`, `.actions`, `.seasons`, `.chip`, `.eps-head`, `.ep*`, `.rail*`, `.ver*`,
`.vlist`, `.vrow*`, `.vthumb`, `.vbody`, `.vtitle`, `.vsub`, `.vbar`, `.vdur`), so the views emit
the frames' own structure and the tokens — including the deferred v0.3 `--progress-fill` / `--row-*`
— stay exactly where they are.

Focus shape is the **final A1**: `focus: { id, flag }` on the focused element (`all/still-water`,
`videos/lakeside-july`, `action:continue`).

## Requests to the stage-0 writer (three one-liners)

1. **`views/index.js` registration** for this family:
   ```js
   import { DetailView } from './DetailView.jsx';
   import { VideoListView } from './VideoListView.jsx';
   // VIEWS: 'item-detail': DetailView, videos: VideoListView
   ```
2. **`Screen.backdrop`** (frame 21):
   ```js
   import { asset } from '../assets.js';
   // if (backdrop) style['--backdrop'] = `url(${asset(backdrop)})`;
   ```
   as `21-item-detail.html` sets `--backdrop` inline on `.screen.backdrop`; the veil is already
   `media.css` `.screen.backdrop`. Without it the screen has no `background-image` at all.
3. **the `wall` row body** (frame 20, `rows` + `container: 'wall'`, read-only shared): render the
   row's `posters` as 2:3 `Poster` tiles — `Poster` currently draws only an `<img>` (cover/detail).
   Props the fixture passes: `src`, `title`, `badge`, `zoom`, `objectPosition`, `focus: { id, flag }`;
   the tile wraps art + title, the ring sits on the tile and the flag at its top-left (API.md §2).
   If the writer prefers `cards` for the row key (with `Poster` props), it is a one-word change on
   my side.

## Export numbers (from this branch)

Measured with `node scripts/export.mjs 22-videos 21-item-detail 20-poster-wall` after a **local,
uncommitted** registration of the two views (request 1) and a local `Screen.backdrop` patch
(request 2) — both reverted before the commit, so the committed tree still edits no shared file.

| Frame | differing pixels | max channel delta | box | needs |
| --- | --- | --- | --- | --- |
| `22-videos` | **0** of 2073600 | **0** | — | request 1 only |
| `21-item-detail` | **0** of 2073600 | **0** | — | requests 1 + 2 |
| `21-item-detail` without request 2 | 1372509 of 2073600 | 100 | x 0..1919 y 0..1025 | request 2 |
| `20-poster-wall` | 1057505 of 2073600 | 246 | x 88..1831 y 204..1021 | request 3 (wall body) |

20's row head (`All` 42 + the spec tag) already matches — the difference box starts where the wall
body would begin. Nothing else is pending on any of the three frames.

## Leftovers from the pre-freeze list

All earlier re-raises are settled (A1 focus shape, A3 view names, A4 field names, `RowHead.specTag`
in `Row`/`RowHead`). The `rail` field names (`heading`, `specTag`, ordered `blocks` of `note` /
`versions` with `VersionRow` props `label`/`detail`/`default`) and the `episodes` block
(`head` + `items`) are implemented by `Rail.jsx` / `DetailView.jsx` in this family; rename them only
if the writer wants a different convention.
