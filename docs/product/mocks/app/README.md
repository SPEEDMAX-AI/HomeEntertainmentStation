# Mock frames as a React app

The 1920×1080 design frames in `docs/product/mocks` rendered from data instead
of hand-written HTML: one component per repeated thing (top bar, row head, card,
progress bar, focus ring, dialog, keypad, list row, poster), one fixture per
frame, and the same `mock.css` + Speed Design System tokens underneath.

**This is a port, not a redesign.** A frame's fixture carries its words and its
artwork; every decision about how it looks is CSS. The export proves it: it
renders the fixture in headless Chrome with the frames' own render command and
compares the result with the frame's PNG pixel by pixel.

**`API.md` is the frozen contract** for fixtures, focus, the views and the
components. Read it before writing a fixture; this file says how to run the
thing.

## Commands

```sh
npm run dev                      # http://localhost:5173/?frame=01-home  (no frame = list of fixtures)
node scripts/export.mjs          # install if needed → build → render every fixture → pixel-compare
node scripts/export.mjs 01-home  # just these frames
npm run compare -- out/01-home.png ../01-home.png   # the comparison on its own
```

`CHROME` (or `CHROME_PATH`) points the export at a specific Chrome; otherwise it
looks at the usual Windows / macOS / Linux locations. The render command is the
one every existing PNG was made with — same flags, same 1920×1080 window, same
`--virtual-time-budget=4000` — and the app awaits its fonts before the first
paint, so a shot can never race a font load.

The export prints one line per frame:

```
01-home  differing pixels 0 of 2073600, max channel delta 0
```

and exits 1 if any frame differs, with the difference box and the first few
pixels. A frame that differs is rendered again, up to five times, before it is
called a regression — but only when the diff is small enough to be the known
rasteriser flake in the documented Chrome command (largest channel delta ≤ 4 on
a hundred-odd pixels of one art box, about one render in five on one worker's
machine). A larger delta is a real difference and fails at once. A design change
is deterministic and fails on every attempt; a clean re-render is printed as
`<frame>: clean on render 2 - render 1 differed` so it is visible and not
swallowed. Nothing is ever accepted as identical — the gate passes only on a
render that matches the reference PNG pixel for pixel.

Renders land in `app/out/`; **the reference PNGs in `docs/product/mocks`
are read-only** — the export never writes them, so a render cannot quietly
become the new reference.

The exported build is what the pixel gate uses. `npm run dev` is for reading and
editing: it lays out identically, but because Vite injects the CSS from JS in dev
the first paint has no styles, and its text antialiasing settles a few units
different (≤ 4/255 on a few hundred pixels). That is invisible and it is dev
only — gate on the export.

## Layout

```
app/
  index.html              the page; ?frame=<id> picks the frame
  vite.config.js          base './' so the build renders from file://
  package.json            React 19 + Vite 7 + @vitejs/plugin-react, as apps/web-launcher-mock
  src/
    main.jsx              mounts App; base.css.js then families.css.js
    base.css.js           imports docs/product/mocks/mock.css
    families.css.js       eagerly imports src/css/*.css (family stylesheets)
    App.jsx               picks the fixture, injects its extra sheets
    registry.js           globs src/fixtures/*.js
    assets.js             'artwork/x.jpg' → the bundled URL
    sheets.js             the per-frame stylesheets (v02.css, live.css, …)
    components/           TopBar RowHead Row Card Poster ProgressBar FocusRing
                          EntryCard Dialog Keypad ListItem Caption Frame Screen icons
    components/<family>/  a family's own components and icons.jsx
    css/<family>.css      a family's own stylesheet
    hooks/useClock.js     the wall clock a frame without a pinned clock follows
    views/<view>.jsx      one view per file; the file name is the view name
    fixtures/            01-home.js and every frame after it
  scripts/
    export.mjs            install → build → render → compare, one line per frame
    compare.mjs           two PNGs → differing pixels + max channel delta
    png.mjs               dependency-free PNG reader
```

## The contract

- **Fixtures are data.** `src/fixtures/<frame>.js` holds the frame's numbering,
  its caption, its top bar, its rows and each card's artwork / title / progress /
  state, and focus as `focus: { id, flag }` on the element that draws it (the id
  carries its row: `continue-watching/dune-part-two`). No markup, no class names,
  no colour, no font size, no radius. The registry globs the directory, so adding
  a frame is adding a file.
- **Components decide markup.** Each component states its props in a comment at
  the top of its file; `01-home.js` is the template every other fixture copies.
- **Tokens stay in CSS.** Colours, type, radii and sizes come from
  `docs/product/mocks/mock.css` (which `@import`s
  `apps/web-launcher-mock/design-system/speed.css`) and the v0.2 sheets. No
  component hard-codes a colour or a size. A row-head rule change is one edit in
  `mock.css`; a row-head *structure* change is one edit in `RowHead.jsx`. The
  two looks the visual review deferred to v0.3 (the progress fill, list-row
  framing) are the `--progress-fill` and `--row-*` tokens at the top of
  `mock.css`, so they stay one edit each.
- **Sheet order.** `mock.css` is imported once in `main.jsx` and goes through
  Vite's CSS pipeline, which is what rewrites the design system's `url()`s for
  the exported build. The v0.2 sheets carry no `url()` and are linked per frame
  from `sheets` in the fixture, in the order the HTML frame links them.
- **Registration is a file drop** (API §9, the parallel build). Six things
  register by file name, so a family adds a frame shape, a component, a glyph or
  a stylesheet without touching a shared file:
  - a view is `src/views/<view>.jsx`, default-exporting one component that takes
    `{ frame }`; the fixture names it `view: '<view>'`. A file named
    `<Name>View.jsx` also registers as `<name>` (`LiveGroupView.jsx` → `liveGroup`), so
    the component keeps the house name and the fixture keeps the view word —
  - a family's components and glyphs live in `src/components/<family>/`, and its
    stylesheet in `src/css/<family>.css` (imported eagerly, after `mock.css`);
  - a fixture is `src/fixtures/<frame>.js`, the frame id is its file name.
  What stays shared is `registry.js`, `assets.js`, `main.jsx`, the primitives in
  `components/`, `views/index.js`, `sheets.js` and `mock.css` — families ask the
  stage-0 writer for those.
- **Icons** are named, never inlined in a fixture. `components/icons.jsx` holds
  the shared base glyphs; a family adds its own to
  `components/<family>/icons.jsx`, which the shared file globs in. `icon('tv')`
  resolves a name to the frame's own SVG. Note the two TV glyphs: `tv` is the
  `.row-ico` device glyph (12a, 70), `live-tv` the `.lv-ico` channel glyph (50).

## State

The port is closed: **59 of 59 frames** render from fixtures through this
component layer, at `differing pixels 0 of 2073600, max channel delta 0`. The
hand-written HTML frames and `play.html` are retired; the app is the source of
truth for the mock set, and the 59 PNGs live in `../baseline/` as the golden
regression reference the export compares against.

Still to come (R5 #1b): the interactive keyboard walkthrough. It drives the same
fixtures and the same components, and its acceptance is the focus order matching
the frames, with no visual change.

## Spellings this layer froze

Names that a family gets wrong at the cost of a whole frame, kept here until they
are lifted into `API.md`:

| thing | the name | not |
| --- | --- | --- |
| `RowHead` spec pill | `specTag` | `pill` |
| `TopBar` tab spec pill | `tabs[].specTag` | `tabs[].pill` |
| focus | `focus: { id, flag }` | `focus: true` + a sibling `flag` |
| half-strength mark | `brackets: true` + `weak: true`, no flag | the `--ink-3` look |
| smart-home dim | `dim: 'offline'` → `.card.offline`; `dim: 'unavailable'` → `.card.unavail` | `.card.unavailable`, `inert` |
| live channel glyph | `icon: 'live-tv'` (`.lv-ico`) | `tv`, which is the `.row-ico` device glyph |
| live channel card | `variant: 'lv'` + `icon: 'live-tv'` + `number` | `art` |
| live no-programme | `noEpg: true` → `.card.lv.no-epg` | an empty `progress` |
| viewAll tile | `variant: 'va'`, no `icon` (the variant draws the chevron) | passing `chevron-right` |
| retro dim | `variant: 'retro no-core'` / `'retro no-bios'` | a `dim` value |
| poster-wall badge | `state` + `stateAt: 'right'` | `badge` |
| progress bars | `ProgressBar kind: 'card' | 'download' | 'live'` | `'prog'`, `'dl'` |
| a sheet's own modifier | `variant`/`hint.variant` carries the sheet's class: `'sh-hint'`, `'in-hint'`, `'dev-hint'`, page `summary.variant: 'sh-src'` | inventing a neutral name |
| a dimmed overlay layer | `dimmed: true` (boolean, `--layer-dim` in the CSS) | a number in the fixture |
| a view | `views/<name>.jsx` or `views/<Name>View.jsx` | an entry in a shared list |
| the view name | `item-detail` (21) and `videos` (22) are the API names, so their files are `views/item-detail.jsx` and `views/videos.jsx` | `DetailView.jsx`, `VideoListView.jsx` — neither derives the frozen name |
| input / folder card art | `icon: 'hdmi-port'` / `'folder'` on a `Card` → `.art.in-art` `.ico` (1.7) | `.art.sh-art`, or the settings row's 1.8 `.row-ico` folder |
