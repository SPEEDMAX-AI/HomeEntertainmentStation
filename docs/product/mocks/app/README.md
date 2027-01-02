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
pixels. Renders land in `app/out/`; **the reference PNGs in `docs/product/mocks`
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
    main.jsx              mounts App, imports mock.css
    App.jsx               picks the fixture, injects its extra sheets
    registry.js           globs src/fixtures/*.js
    assets.js             'artwork/x.jpg' → the bundled URL
    sheets.js             the per-frame stylesheets (v02.css, live.css, …)
    components/           TopBar RowHead Row Card Poster ProgressBar FocusRing
                          EntryCard Dialog Keypad ListItem Caption Frame Screen icons
    hooks/useClock.js     the wall clock a frame without a pinned clock follows
    views/               the frame shapes (rows) a fixture can name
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

## State

Ported and pixel-matched: `01-home`. The shared layer also renders
`01-home-offline`, `02-same-title`, `03-no-sources` and `04-game-states` at zero
diff — those four are batch a's to commit. The hand-written `../*.html` frames
and `../play.html` are untouched and still the working artifact for the other
frames; `../build-play.mjs` still reads them. Nothing here is wired into
`play.html` yet.
