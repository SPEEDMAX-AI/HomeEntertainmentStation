# Component demand — batch b (pass 2: overlays)

Frames: `05-playback`, `06-unsupported`, `15-quick-menu`, `05-return`.
Branch `design/mocks-react/b`, rebased onto `origin/design/screens-2` @ `1e6c146` (frozen `API.md`).
Fixtures: `docs/product/mocks/app/src/fixtures/<frame>.js`, flat, default export only.
Nothing is ported beyond what the frozen layer already draws — waiting for pass 2's sha.

## 1. Status against API.md §3

| Frame | `view` | In §3? | Exports today |
| --- | --- | --- | --- |
| `05-return` | `rows` | yes | **yes — differing pixels 0 of 2073600, max channel delta 0, PNG byte-identical** |
| `06-unsupported` | `underDialog` | yes, pass 2 | no — view not in `views/index.js` yet |
| `15-quick-menu` | `quickMenu` | yes, pass 2 | no — view not in `views/index.js` yet |
| `05-playback` | `stage` | **no** | no — see 3.1 |

## 2. What I changed for the freeze

- Views renamed to §3's words: `dialog` → `underDialog`; `quickMenu` kept; `stage` kept pending 3.1.
- §2: the launcher layer carries `dimmed`; no ring, no `weak`, no flag in it while an overlay is up,
  so no card in a `launcher` layer carries `focus`.
- §4: the dialog payload uses `Dialog`'s frozen prop names — `variant: 'cover'`, `cover`, `icon: 'error'`,
  `title`, `body`, `action { label, flag }` (it replaces the stage-0 `poster` / `message` / `error`).
- §3: the panel carries `kind: 'list'` (`15-quick-menu-confirm` will be `kind: 'confirm'`).
- §1: no colour, font size, radius or CSS-owned geometry in any of the four fixtures; `clock: '21:15'`
  literal on every top bar; asset path tails (`artwork/…`, `wallpapers/…`), no `../../`; the snapshots stay
  snapshots — `15-quick-menu` keeps `Continue watching 5` over four cards and only `05-return` has `All`.

## 3. Re-raised against API.md

### 3.1 `05-playback` has no view in §3, and both near ones are pass 3

§3 lists `player` (33) and `livePlaying` (53) — each full-bleed — and §7 puts both in **pass 3**. Batch b is
**pass 2**. `05-playback` is a full-bleed still with no chrome at all: no control bar (so not `player`),
no LIVE strip (so not `livePlaying`), no focus, nothing focusable. Either:

- (a) a `stage` view rides along in pass 2 — my fixture already says `view: 'stage'` with
  `screen: { stage: 'artwork/the-last-of-us.jpg' }`, or
- (b) confirm `05-playback` goes with pass 3 and I report its number then.

Either is fine; I need to know which, so the batch does not half-land. One implementation detail for whoever
writes it: `.stage` is `inset: 0` in the 1080 px `.screen` and `.caption` is `z-index 30` with an opaque
`--bg`, so the bottom 54 px of the artwork are **covered, not reserved** — the image must not be laid out as
1026 px tall.

### 3.2 §2 says `focus: { id, flag }`; the tree says `focus: true` + a sibling `flag`

§2: "focus is data on the element that draws it: `focus: { id, flag }`". On the same commit,
`src/fixtures/01-home.js` (line 42) and `Card.jsx` use `focus: true` with a separate `flag: 'Focus'`, and
`Dialog.jsx` reads `action.focus` + `action.flag`. My four fixtures follow the tree, so `05-return` keeps
exporting at 0 differing pixels.

If pass 2 switches to the object form, please say (a) what `id` holds — the item id, or a focus-stop id like
`card-continue-2` — and (b) whether the dialog action and the quick-menu rows take the same object or keep
`focus: true` + `flag`. I will switch all four fixtures in one edit and re-run `05-return`. I would rather not
guess and end up with two focus shapes inside one batch.

### 3.3 §1 vs §2 on `dimmed: 0.42`

§1 forbids "no geometry number that CSS already owns"; §2 hands the launcher layer `dimmed: 0.42`; §4 gives
`Screen` a `dim` (`filter: brightness(.42)` on the whole subtree). `0.42` is `mock.css` `.behind`'s value, so
it is a number CSS owns. I wrote `dimmed: 0.42` because §2 is the sentence about my frames — if the writer
prefers `dimmed: true`, or a `Dim` boolean on `Screen`, say so and I will drop the number. Nothing else in my
data depends on it.

### 3.4 Two small ones

- §3 names the views but not the keys inside `screen` for the overlay views. I used `screen.launcher`
  (the dimmed layer: `dimmed`, `topBar`, `rows`) plus `screen.dialog` / `screen.quickMenu`, following §3's
  wording ("launcher layer dimmed + Dialog"). Rename freely — it is data.
- §6 describes `node scripts/export.mjs [frame ...]`; the script on `1e6c146` still takes `--frame <id>` and
  defaults to `01-home`, so my numbers below come from `npm run export -- --frame 05-return`. Presumably part
  of the writer's pass; flagging so nobody reads the difference as a failed run.

## 4. What batch b asks of pass 2

Nothing beyond my Phase A list — it is all in §3/§4 now. The three asks, in order of how much they cost:

1. **`underDialog`** (06): the dimmed launcher layer + `Screen.dim` + `Dialog` in its `cover` variant.
2. **`quickMenu`** (15): the view + the `QuickMenu` panel, `kind: 'list'`. The one geometry trap: the focused
   row's pill sits at `row right + 18px` = 1826, i.e. 6 px **inside** the panel's right edge (1832) and ends
   past it over the frame's 88 px right margin — `overflow` on the panel must stay visible or the pill is
   clipped. The rest (460 px rail, `caps` heading at 20 px, four 78 px rows, `--quiet-hover` on the focused
   row with `--ink` text) is already in `mock.css`.
3. **The `stage` question** — 3.1.

`05-return` needs nothing: it is the only frame of mine the frozen layer already reproduces.

## 5. Deferred defects (§5)

My frames touch **B only**: the progress bars draw in `--accent` (in `05-return` and in both dimmed launcher
layers). B is a token, so it reaches my four frames with no fixture change and no prop. C, D and E do not
appear in batch b — no list rows, no `.screen.dense` or type floor, no `--ink-3` / `--panel` / `.switch.on`,
no keypad, no lock screen. No fixture of mine carries a colour, font size or radius.

## 6. What I checked

- `npm run export -- --frame 05-return` on `1e6c146`: differing pixels **0** of 2073600, max channel delta
  **0**, "wrote 05-return.png (byte-identical to the frame PNG)". That is also the stale-baseline check: the
  row heads come out Instrument Sans sentence-case 28 px, the `.meta` counts 20 px `--ink-2`, the focused
  card's large brackets hug the tile with the `Focus` pill inside at 10/10, the three progress bars in
  `--accent` — all from the existing components and `mock.css`, with no shared file touched.
- A script over the four `.html` frames vs the four fixtures, in the frozen shape: caption
  `tag`/`num`/`name`/`note` and `<title>` byte-for-byte, the ordered image sequence, top-bar wordmark and
  clock, row titles and counts, card titles, progress values and how many cards carry a bar, which card and
  which menu row are focused, the dialog title/body/action/flag, the quick-menu heading and row labels.
- `npm run export -- --frame 05-playback` fails cleanly (renders the "names view" message, reference PNG left
  alone) — which also proves all four fixtures import and the registry globs them.

Not verified: the pixel numbers for `05-playback`, `06-unsupported` and `15-quick-menu` are **unmeasured**,
not known-good — their views do not exist yet. When pass 2 lands I port those three, run the export for each
under `node scripts/export.mjs`, and report every number. Anything I cannot reproduce without changing a
design value I will stop and report rather than adjust.
