# Batch a — demand list (Phase A, updated after the stage-0 read)

Frames: **01-home-offline**, **02-same-title**, **03-no-sources**, **04-game-states**.
Fixtures: `app/src/fixtures/<frame>.js` (flat, one file per frame, the 01-home shape).

Base for everything below: `origin/design/screens-2` @ `40d6fd9` (stage 0).

## State after porting onto stage 0

| frame | view | pixel diff vs the frame PNG | needs |
| --- | --- | --- | --- |
| 01-home-offline | `rows` | **0 of 2073600**, byte-identical | — |
| 02-same-title | `rows` | **0 of 2073600**, byte-identical | — |
| 03-no-sources | `empty` | not rendered | a new view + the empty-state entry card |
| 04-game-states | `rows` (`variant: 'games'`) | **0 of 2073600**, byte-identical | — |

No shared file was edited and no fixture carries a colour, size, radius or font.

## Covered by stage 0 — no request

The nine components and the `rows` view already reproduce everything in 01, 02
and 04 that the Phase-A demand list asked for:

- `TopBar` — plain brand (no divider, no tabs), `Search` + `Settings`, `net.online: false`
  for the offline frame, pinned clock with the design system's `.dcolon`.
- `RowHead` / `Row` — sentence-case title, number-only `meta`, 40 px strip.
- `Card` — `inert` / `loading`, `progress`, `download`, `play`, `state` badge,
  `flag`, `inertTag`, `same`, `focus`, `weak`, `brackets`.
- `FocusRing` — `lg` vs `sm`, and `weak` giving the small half-strength mark.
- `ProgressBar` — `prog` (value) and `dl`.
- `Screen` — `variant: 'games'`.

Two Phase-A requests are now moot, so they are closed:

- **Row-scoped focus** — the format makes focus a card's own prop (`focus: true`),
  so the two copies of `Dune: Part Two` cannot share it. Nothing to add.
- **Per-card state** — `inert` / `loading` are already per-card props; 01 sets them
  on every card, 04 mixes them in one row. No screen-level mirror.

## Still open

1. **`empty` view + entry card (03-no-sources) — blocking.** `src/views/index.js`
   has only `rows`. The frame is `.empty` (a 800 px flex centre) wrapping
   `.entry.t-panel` with the large bracket, a `Focus` pill, `h1` 64 px, body
   32 px and the `hint` line — `Dialog` is a different shape (1040 px, centred at
   46 % over a dimmed launcher), so please add an `EntryCard` rather than
   overloading it. My fixture currently proposes
   `screen.empty = { title, body, hint, focus, flag }`; `view: 'empty'`. Change
   the shape at the freeze and I will follow. Today the app renders its
   "names view … which src/views/index.js does not have" fallback for this
   fixture, which is why it is not committed as passing.
2. **`ProgressBar kind="dl"` takes no value.** `mock.css` hardcodes
   `.dl i { width: 42% }` while the badge text is the separate string
   `Downloading 42%`. The frame matches today, but the bar and the badge are two
   independent 42s. Per point 4 of the Phase-B rules this is exactly the shape
   of an accepted defect that must stay switchable: please give `dl` a `value`
   (the accent/number is data, the colour stays CSS) so a different download
   cannot draw a 42 % bar. My fixture passes no number — `download: true` only.
3. **Progress colour is a token, not a fixture field.** `.prog i` is `--accent`
   today and the review's target is `--ink` (deferred to v0.3). 01 and 02 read
   `progress: 32` / `68` / `61` / `74` and nothing else, so the v0.3 switch stays
   one CSS edit. Please keep it that way.
4. **04's brackets on unfocused cards.** `brackets: true` + `weak: true` on the
   two non-runnable cards reproduces the frame, and it stays a prop. Worth
   recording that this frame draws the weak mark on cards that are not focused
   while `60-retro-row` does not — the PNG is the gate, so batch a keeps it; if
   the design line ever rules the frame wrong, dropping `brackets` is the whole
   change.

## Notes for the freeze

- **Extra sheets**: none of these four frames links anything but `mock.css`, so
  they omit `sheets` (as 01-home does). Confirm that is the intended default.
- **`README.md` State** still says "Ported and pixel-matched: `01-home`"; it can
  list 01-home-offline / 02-same-title / 04-game-states once this lands.
- **Fixture paths** now follow the convention: `app/src/fixtures/<frame>.js`, one
  frame per file, no per-batch folders. The Phase-A `fixtures/batch-a/` folder is
  gone.
- **Asset paths** are the tails `assets.js` resolves (`artwork/…`, `wallpapers/…`),
  and the top bar logo stays the component's own `assets/logo_avatar.png`.
