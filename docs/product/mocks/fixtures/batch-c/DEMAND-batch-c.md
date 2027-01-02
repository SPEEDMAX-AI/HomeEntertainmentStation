# Batch c — component demand list (Phase A)

Frames: `15-quick-menu-confirm`, `07-movie-folders`, `07-movie-folders-empty`, `07-add-folder`.
Branch: `design/mocks-react/c` (cut from `origin/dev` at `3b6ddc4`).

Phase A deliverable: this list + four data-only fixtures next to it (`<frame>.js`, no imports, no
JSX, no class names, shaped like `apps/web-launcher-mock/src/data/launcher.js`). No component
code, no CSS, no frame rewrite in this phase. Everything below is a request to the design line,
which owns the union and the single write to shared files.

## What the four frames draw

| Frame | Screen | Body |
| --- | --- | --- |
| `15-quick-menu-confirm` | `.screen` (with top bar) | home rows behind, dimmed whole, + right-rail quick-menu panel in its confirm state |
| `07-movie-folders` | `.screen.bare` (no top bar) | caps, page title, group (heading + 2 source rows + hint), one entry row |
| `07-movie-folders-empty` | `.screen.bare` | caps, page title, one entry row — no group, no rows, no empty-state sentence |
| `07-add-folder` | `.screen.bare` | caps breadcrumb, page title, 3 candidate rows, hint line |

One focus per screen in every frame. Nothing is focusable behind the quick menu.

## The nine named components

### `TopBar` — `15-quick-menu-confirm` only

```
brand: { name: 'Station', logo: <logo_avatar.png> }   wordmark Doto 34px, uppercase .12em, 44px round logo
tabs: []                                              empty here; 09/10 supply the plugin tab. With no tab the bar
divides nothing — mock.css `.tv-brand.plain` drops the divider, so
                                                      derive it from an empty `tabs`, not a fixture flag
entries: [ { id, icon: 'search'|'settings', label, active: false } x2 ]   same icon+label shape, 26px apart
net: { state: 'online', label: 'Online' }             8px --status-ok dot + 20px --ink-2 label
clock: '21:15'                                        26px Doto digits with the two-dot .dcolon separator
```

No focused/active entry in this frame. The bar sits straight on the wallpaper and carries the
0 1px 12px text-shadow (mock.css) — the component owns that.

### `RowHead` — `15-quick-menu-confirm` (2 rows)

```
title: 'Continue watching' | 'Recently played'      natural case in the fixture; the voice is CSS's call
meta: 5 | 4                                         the hub's total, not the number of cards drawn
```

No `viewAll` card and no `stale` flag in v0.1 (README). `meta` should stay a number if you can.

**Baseline question, see Q1: the row head voice differs between `origin/dev` and
`origin/design/screens-2` and so does this frame's PNG.**

### `Card` — `15-quick-menu-confirm` (7 cards)

```
art: <image src>           300x156, --r-card, object-fit cover
title: 'Dune: Part Two'    23px Instrument Sans 500
progress: 32|68|61|74      optional; absent on the 3 Recently played cards
```

States needed here: plain only. No `sub` line, no badge, no `inert` / `loading`, and **no focus
bracket on any card** — the focus is on the overlay choice. Two cards carry the title
`The Batman`, one in each row; the fixture ids are unique per row.

### `ProgressBar` — `15-quick-menu-confirm` (4 bars)

```
value: 32 | 68 | 61 | 74      one variant: on-art bar, 6px tall, inset 14px left/right/bottom,
                              radius 99px, track --track-bg, fill --accent, no label
```

### `ListItem` — the three `07-*` frames, **three different row shapes**

This is the load-bearing request. All three are "focusable row, icon?, title, second line?,
removable?", but they are not one geometry. The component (or three sibling components on a
shared base) must own the differences, not the caller:

| | source row (`.folder`) | entry row (`.set-row.standalone`) | candidate row (`.picker`) |
| --- | --- | --- | --- |
| frames | `07-movie-folders` x2 | `07-movie-folders` x1, `07-movie-folders-empty` x1 | `07-add-folder` x3 |
| height | min 104 | min 104 | 88 |
| top margin | 34 | 40 (standalone: clear of the group's hint) | 12 |
| padding | 0 28 | 0 28 | 0 26 |
| box | `--surface`, 1px `--border`, radius 14 | same | same |
| leading icon | none | 30px `folder-plus`, `--ink-3`, gap 22 | 26px `folder`, `--ink-3`, gap 16 |
| title | 32px serif `--ink` | 28px Instrument Sans 500 `--ink` | 30px serif `--ink` |
| second line | 20px `--ink-2` (`42 items`) or `--status-err-ink` (`Error`) | 20px serif `--ink-2` | none |
| trailing | `Remove` button, 62px tall, padding 0 24 | `›` 24px `--font-label` `--ink-3`, pushed right | none |
| focus bracket | `bk bk-lg` (32px arms) | `bk bk-lg` | `bk` (15px arms) |
| flag anchor | above the row: left 0, top -36 | inside, right 96, vertically centred | inside, right 26, vertically centred |

Props this implies:

```
variant: 'source' | 'entry' | 'candidate'        drives every row of the table above
icon?: 'folder' | 'folder-plus' | <glyph id>
title: string
subtitle?: string
subtitleTone?: 'default' | 'error'                'Error' takes --status-err-ink
action?: { kind: 'remove', label: 'Remove' }      the trailing secondary button
affordance?: 'chevron'                            the › (see the 91-files-browser frame: same glyph means "OK opens it")
focused: boolean
focusFlag?: string                                'Focus' | 'Focus · OK removes it'
```

Semantics behind the pixels, from README "Confirmed by product": OK on a focused source row
removes it with **no** confirm, `Add folder` is the last row, focus opens on the first source
row, and with zero sources only `Add folder` is drawn and already focused. The confirm step
belongs to `15-quick-menu-confirm`, never to a source row.

### `FocusRing` — both sizes are used in this batch

```
size: 'lg'   32px arms, 8px dot grid, 2.2px dots, inset 12   -> source rows, entry rows
size: 'sm'   15px arms, 5px dot grid, 1.5px dots, inset 8    -> candidate rows, quick-menu choices
flag?: string                                              the annotation pill beside the ring
```

The flag pill (four anchor placements drawn in this batch, plus a fifth `.remove` anchor that
mock.css keeps for the focus-on-button case) is `--pill-active` bg / `--pill-active-ink`
text, 15px label 500, padding 3px 8px, radius 4px. **Ask: the anchor is owned by the host
variant** — a candidate row puts it at right 26, an entry row at right 96, a source row above the
box at top -36, a quick-menu row outside its right edge. That is not something a fixture should
carry.

### `Dialog` — **not used by this batch**

`15-quick-menu-confirm` is *not* the centred 1040px `.dialog` (that is 06 / 52 / 61 / 72 / 81 /
92). It is the quick-menu overlay: `.quick-menu.t-panel`, 460px wide, `right: 88px`, vertically
centred, padding 26px 24px 24px, `--panel` + 20px backdrop blur + 1px `--panel-border`,
radius 18px. Inside it the confirm state is:

```
quickMenu: { kind: 'quick-menu-confirm', title: 'Restart?', choices: [Cancel, Restart now] }
  .caps title   20px label 450 --ink-3, block, padding 0 10px 16px
  .qm-row       78px, padding 0 22px, radius --r-btn (10px), 26px Instrument Sans 500, --ink-2
  gap           6px between rows
  focused row   --ink on --quiet-hover + sm bracket + flag outside right (margin-left 18)
```

Demand: an overlay-panel component (or a `Dialog` variant) that carries both quick-menu states —
the four-row list (`15-quick-menu.html`, another batch) and this confirm, which swaps the four
rows for the question plus two choices. It is a right rail, not a centred box: no 52/60 dialog
padding, no `dialog h1` typography, no error icon ink, and it does not dim itself — the whole
launcher behind it is dimmed to 0.42 (below).

### `Keypad` — not used by this batch (no PIN entry in these four frames).
### `Poster` — not used by this batch (all art here is 300x156 landscape; no portrait poster).

## Primitive the nine do not obviously cover

1. **Frame/screen wrapper variants.** `.screen` (padding-top 148, top bar) vs `.screen.bare`
   (padding-top 88, no top bar) — three of my four frames are `bare`. Data carries it as
   `topBar: null`. Plus the **dimmed launcher** host: `.behind` is inset 0, padding 148 88 0, the
   same veil + wallpaper, `filter: brightness(0.42)`, with the overlay drawn on top. One prop
   (`dim: 0.42`) is enough; every dialog/overlay frame in the set dims by the same amount.
2. **`SpecFlag`** — the light pill above (also the `SPEC` pill in the caption strip).
3. **`Caps` kicker** — 20px label 450 `--ink-3`. Three placements across my frames: standalone
   page kicker (`Settings`), breadcrumb kicker (`Settings › Content sources`), and the panel title
   inside the quick menu (`Restart?`); the last is the only one that adds its own padding
   (0 10px 16px, block).
4. **`PageTitle`** — Instrument Sans 500, 52px, -0.03em, `--ink`, margin 8px 0 6px.
5. **`Group` + `GroupHead`** — a settings group (`margin-top 24px`) with an
   Instrument Sans 500 26px natural-case heading and `margin-bottom 14px`. **Not `RowHead`**: no
   count, different type, different voice. Either a separate component or an explicit variant.
6. **`Hint`** — 22px `--ink-2`, line-height 1.45, max-width 1080px, margin-top 12px (used twice:
   under the source group, and under the candidate list).
7. **`Button` variant `secondary-small`** — `.btn.btn-secondary` with the mock's overrides:
   Instrument Sans 500 22px, letter-spacing 0, 62px tall, padding 0 24. The `.remove` flag anchor
   (left 100%, centred, margin-left 18) exists in mock.css for the focus-on-button case.
8. **`Chevron`** (›) — 24px `--font-label` `--ink-3`, `margin-left: auto`. Same glyph as the
   `91-files-browser` rows.
9. **`Icon` glyph ids** — drawn as stroked SVG at 24x24, `stroke-width 1.8`, round caps and
   joins, `--ink-3` in rows: `folder` (`M3 7h7l2 3h9v9H3z`), `folder-plus` (same path plus
   `M12 13h6M15 10v6`), `search` (circle r7 + `M20 20l-3.5-3.5`), `settings` (gear: circle r3.2 and
   the 1.65-radius cog path). The pixel diff sees these paths, so they must not be swapped for a
   library icon.
10. **`EmptyLine`** (`.empty-line`) — not in my four frames (`07-add-folder-empty` is another
    batch) but the same settings-page family; worth one shared primitive so the two batches
    agree.

## Questions for the design line

- **Q1 — which PNG is the reference for `15-quick-menu-confirm`?** `origin/dev` and
  `origin/design/screens-2` differ on that file and only on that file among mine
  (`docs/product/mocks/15-quick-menu-confirm.png`: 980393 vs 981093 bytes). The cause is R4 #20:
  on dev `.row h2` is still uppercase Doto 26px, on design/screens-2 it is Instrument Sans 500
  28px sentence case. My fixture data is identical either way (`title: 'Continue watching'`,
  natural case) — but the frozen `RowHead` carries one rule and the pixel diff will see the other.
  Please say which one, so I do not port against the wrong baseline.
- **Q2 — fixture format and location.** Mine are `docs/product/mocks/fixtures/batch-c/<frame>.js`
  (ESM, no imports, no JSX). If the frozen format renames fields or moves the directory, I adapt
  in Phase B; the field names in use are `caption{spec,num,screenName,note}`, `topBar|null`,
  `dimmed`, `caps`, `pageTitle`, `rows[{title,meta,cards[{title,art,progress?}]}]`, `group|null`
  (`{title, sources[{name,subtitle,tone,action}], hint}`), `entries[{icon,title,subtitle,affordance}]`,
  `candidates[{name,icon}]`, `hint`, `overlay{kind,title,choices}`, `focus{id,flag}`.
- **Q3 — assets.** I kept each frame's verbatim image reference (relative to
  `docs/product/mocks/`, e.g. `../../../apps/web-launcher-mock/public/artwork/dune-part-two.jpg`).
  If the frozen layer resolves images from a Vite public root, give me the mapping — the pixels must
  still come from those same files.
- **Q4 — semantic vs literal.** Rows carry `icon: 'folder-plus'` and `affordance: 'chevron'`, not
  the glyph itself. Confirm the component owns the glyph, or tell me to put literal strings in.
- **Q5 — per-variant focus geometry** (bracket size and flag anchor in the table above): confirm
  the host component owns it rather than the fixture.
- **Q6 — `RowHead.meta`** as a number (5, 4) — fine, or do you want a preformatted string?

## Not verified in Phase A

No export, no pixel diff: there is no frozen API, no export/diff script on this branch and no
stage-0 sha yet. The only checks run here are that the four fixtures parse as ES module syntax
and that every caption field and visible string in them matches the source `.html` verbatim
(caption `SPEC` pill, number, screen name, `<em>` sentence, headings, hints, caps, flags, metas).
