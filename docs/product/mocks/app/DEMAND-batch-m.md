# Component demand list — batch m (frames 52, 53, 60, 61)

Base: `origin/design/screens-2` @ `40d6fd9` (stage 0 app + P0-5 row heads).
Fixtures: `app/src/fixtures/{52-live-error,53-live-playing,60-retro-row,61-retro-blocked}.js`,
shape copied from `app/src/fixtures/01-home.js`. Data only — no markup, no class
names, no colours or sizes; every string is the frame's own.

Checked against the frame HTML (throwaway script, not committed): caption tag / num /
name / note, dialog title + message + action label + flag + poster, live badge /
channel / now / next, card titles, state badges, progress widths, channel numbers,
row heads + meta + pill, art paths, asset resolution, and that no card uses a prop
outside `Card.jsx`'s documented set — 23/23, 25/25, 17/17, 23/23.

Ported without any new component, needing nothing from this list:

- `53` and `52` set `sheets: ['live']`; `60` and `61` set `sheets: ['v02']`.
- `60` uses `view: 'rows'` and renders today, apart from item B below.

## 1. What is still missing (the freeze ask)

### A. Two views (`src/views/index.js` has only `rows`)
- **`rows-dialog`** — `52`, `61`: the page (top bar + rows) drawn dimmed as a whole,
  with the `Dialog` panel on top. Dialog sits outside the filtered subtree.
- **`live`** — `53`: fullscreen picture, no `Screen`, no top bar, no rows. Fixture
  gives `screen: { topBar: null }` plus a `live` block (see item E).

### B. `Card` — channel art (icon + number instead of a poster) — `52`
Card always renders `<img src={asset(art)}>`; `asset(undefined)` throws. A channel has
no poster (live.css header), so the card needs, for `variant: 'lv'`:
- `icon` glyph key — the stroked TV of the frames (`.lv-ico`, 62×62, `--ink`); needs a
  `TvIcon` in `icons.jsx`, copied from the frame's `<svg>`;
- `number` — `live.number`, drawn top-left in the art box (`.lv-num`, 16/12, 22/450,
  `--ink-2`); optional on the wire, always present in my frames (1 / 12 / 20 / 31);
- `sub` — already supported: the second line is `now.title` (`News at nine`, …),
  `progress` already supported.
Art box border (`.lv-art`, 1px `--border`) and the icon centring are live.css; the
component only has to select the variant.

### C. `Card` — the retro art dim — `60`, `61`
`Card.jsx` builds `['card', variant, inert, loading, focus, weak]`. v02.css dims a
blocked game with `.card.retro.no-core .art img` / `.card.retro.no-bios .art img`
(`saturate(.45) brightness(.7)`) and sets its title to `--ink-2`. Nothing in Card
emits `no-core` / `no-bios`.
My fixtures therefore carry `reason: 'missing-core' | 'missing-bios'` (the hub's
`runnable.reasonCode`, next to the badge word in `state`). Ask: Card maps `reason` to
that class (or takes an explicit art-dim variant). The badge itself is already
`state` — no change.

### D. The dimmed page behind a dialog — `52`, `61`
mock.css `.behind` is `filter: brightness(0.42)` over the page subtree, wallpaper
included; it is a filter on the page, not a scrim. `Screen`/`Frame` have no such mode
and the dialog must stay outside it. Part of view A, but the filter belongs to
`Screen` (it owns `.screen` and the wallpaper).

### E. The live playback chrome — `53` (no component covers it)
Requesting one component (`LivePlayer`) or the `live` view owning the same values.
Fixture block:

```
live: { picture, onAir: { badge, channel: { number, name } },
        now: { title, time }, next: { label, title, at }, transport: null }
```

Geometry from live.css, in numbers:
- **stage**: `inset: 0`, image `object-fit: cover`.
- **shade**: `inset: 0`;
  `linear-gradient(180deg, color-mix(in srgb, var(--bg) 58%, transparent) 0%, transparent 24%, transparent 60%, color-mix(in srgb, var(--bg) 84%, transparent) 100%)`
  — deliberately not `--mock-veil`: it follows the still.
- **on-air block**: left 88, top 64, flex, gap 18.
  - `Live` pill: `--accent` on `--accent-ink`, 20/500, letter-spacing .08em,
    uppercase, padding 6×14, radius 999, 8px `--accent-ink` dot, gap 10.
  - channel line: 34/500 title font, `--ink`, shadow `0 1px 14px rgba(0,0,0,.6)`;
    number `--ink-2`, 12px before the name.
- **strip**: left 88, right 88, bottom 88, flex, align-items flex-end,
  justify space-between, gap 40.
  - left: now title 40/500, letter-spacing −.02em, `--ink`, shadow
    `0 1px 16px rgba(0,0,0,.65)`; time 24px `--ink-2`, margin-top 8, shadow
    `0 1px 12px rgba(0,0,0,.6)`.
  - right (right-aligned): `Next` 18/450 uppercase, letter-spacing .06em, `--ink-3`;
    next title 28/500 `--ink-2`, margin-top 6, shadow `0 1px 12px rgba(0,0,0,.6)`;
    start time 20px `--ink-3`, margin-top 4.
- **no transport**: no seek bar, no pause, no subtitle/audio pills — `transport: null`.

### F. `icons.jsx` — one more glyph
`TvIcon` (the frame's 24×24 viewBox TV, stroke 1.6, drawn at 62px by `.lv-ico`) for
item B. `SearchIcon`, `SettingsIcon`, `ErrorIcon` already cover the rest of my frames.

## 2. Phase-A asks that stage 0 already answers — nothing to do

Recorded so they do not get re-litigated in the freeze:

- **FocusRing** — `size="sm"` is `.bk` (15px arms) with `.weak` at 45 %; that is
  exactly frame 60's focused-but-blocked card, so `focus: true, weak: true` is all the
  fixture passes. Frames `52`/`61` use `.bk` on the dialog button via
  `FocusRing size="sm"` inside `Dialog`.
- **Flag placement** — no prop needed: `v02.css` puts a `.card.retro .flag` at
  top 52/left 10 (clear of the reason badge) and `mock.css` puts
  `.dialog .hit .flag` outside the button's right edge. Both follow from the class the
  component already emits (`variant: 'retro'`, `.hit`).
- **Dialog** — `Dialog.jsx` covers both my dialogs: `error` icon + title, one
  `message`, one `action` with `focus` and `flag`, optional `poster` cover. The 30px
  gap above the button and the flag outside the ring are `mock.css`, not props.
- **Dialog body max-width** — the HTML frames set `.lv-fail-body` 980 (52) and
  `.dlg-body` 1040 (61), but the dialog's content box is 1040 − 2×60 = **920**, so
  neither rule ever binds. No prop, no class needed; my fixtures do not carry them.
- **Not colour alone** — the notice carries the circled `!` (`ErrorIcon`) plus text.
- **TopBar** — its defaults are what my three home frames draw (`Station`, Search,
  Settings, Online); fixtures pin only `clock: '21:15'`. The hoisted top-bar fixture I
  asked for in Phase A is unnecessary now — the defaults are the one copy.
- **Assets** — `asset()` resolves the bare tails; my fixtures use
  `artwork/hdmi-sports.jpg`, `wallpapers/lake.jpg`, … (no leading slash) and never
  touch the logo. All 12 paths resolve.
- **ProgressBar** — `value` 0-100, values straight from the frames: 55/30/8/72 (52)
  and 32/68/61/15 (60).
- **RowHead** — `pill` carries 60's `Games, not emulators · reason said at
  cataloguing`; `meta` is the hub's count (5 behind four cards, as the frames draw it).
- **Retro variant class** — `Card` already emits `variant: 'retro'`, which is what
  picks up v02.css's dim-title rule and flag offset.

## 3. Accepted defects stay in CSS, not in the fixtures

Checked against the deferred list: no fixture carries a colour, a size, or a class.

- **Progress bar accent → `--ink` (item B)** — my four frames pass a number
  (`progress`) and nothing else, so the token swap is one `mock.css`/`live.css` edit;
  no fixture changes. `52`'s channel cards and `60`'s Continue watching cards are the
  two places it shows.
- **Framed list rows / type floors / `.screen.dense` 23 px / `--ink-3` / `--panel` /
  `.switch.on` / lock `102`'s red `!`** — none of those appear in frames 52, 53, 60 or
  61: no list rows, no dense screen, no switch, no lock.

## 4. Notes for the freeze

1. `view` names (`rows-dialog`, `live`) are mine, chosen in the layer's own style —
   rename them in the freeze and I will match; the data does not change.
2. `dialog` sits beside `screen` in the fixture (the Screen is the canvas the view
   draws; the dialog is the overlay it puts on it). If the freeze prefers it inside
   `screen`, it is a one-line move in each of my two fixtures.
3. `53` sets `screen: { topBar: null }` with no `rows` — a deliberate record that the
   frame draws no chrome, so the `live` view cannot inherit a top bar by accident.
4. `52`'s `meta: 5` over four cards, and `60`/`61`'s `meta: 4`, are the hub's counts,
   not the cards drawn.
