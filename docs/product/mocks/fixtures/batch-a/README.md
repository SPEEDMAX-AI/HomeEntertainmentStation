# Batch a — fixtures for 01-home-offline, 02-same-title, 03-no-sources, 04-game-states

Phase A, data only: no markup, no components, no shared-file edits. One module per
frame, following the shape of `apps/web-launcher-mock/src/data/launcher.js` (plain
named exports, artwork paths relative to the asset root). The frame's HTML is the
reference; the caption strings, titles, counts, card order, artwork, progress,
focus and spec marks are transcribed from it verbatim and were diffed against the
HTML mechanically (see the check at the end of this file).

**This shape is a proposal.** The fixture format is published at the API freeze;
when it lands, only these four modules change.

| file | frame |
| --- | --- |
| `01-home-offline.js` | `docs/product/mocks/01-home-offline.html` |
| `02-same-title.js` | `docs/product/mocks/02-same-title.html` |
| `03-no-sources.js` | `docs/product/mocks/03-no-sources.html` |
| `04-game-states.js` | `docs/product/mocks/04-game-states.html` |

## Shape

```js
export const docTitle = '12.0 · 1 Home (offline)';   // the frame's <title>
export const caption  = { spec, num, name, sentence }; // the bottom strip, verbatim
export const screen   = { variants: [] };             // mock.css frame variants on .screen
export const topBar   = { wordmark, wordmarkDivider, tabs, entries, network, clock };
export const rows     = [ { id, kind, title, metaCount, cards: [ card ] } ];
export const empty    = null;                         // or the empty-state entry
export const focus    = { target, strength, ok };
```

`card`:

```js
{
  id,          // library item id; unique only inside its row (see 02)
  title,
  art,         // '/artwork/…' or '/wallpapers/…' — public-relative
  state,       // 'ready' | 'inert' | 'loading'
  progress,    // 0..1, optional thin accent bar on the art
  play,        // true draws the play triangle on the art
  badge,       // short reason badge over the art, verbatim
  download,    // 0..1, optional download bar on the art
  ok,          // 'launch' | 'none' — what the confirm key does (04 only)
  spec,        // review marks the frame draws: { bracket, flag, pill } — see below
}
```

Field notes:

- **`focus.target` is row-scoped**: `{ rowId, cardId }`, key `${rowId}:${cardId}`.
  That is the whole point of 12.0·2: `dune-part-two` sits in `continue` and in
  `all`, and the focus key names the row so the two copies never share focus.
  12.0·3 focuses the empty-state entry instead: `{ entry: 'add-content' }`.
- **`focus.strength`** is `'strong'` (large bracket, `bk bk-lg`) or `'weak'` (the
  same mark **smaller and at 45 %**, i.e. `bk` + `.weak`, not `bk-lg` at 45 %).
  01-home-offline is weak because the cached snapshot is read-only.
- **`state`** is per card: 04 mixes `ready` / `inert` / `loading` in one row;
  01-home-offline is the offline snapshot, so every card is `inert`.
- **`spec`** holds the light review pills and any bracket the frame draws that
  focus alone does not explain:
  - `flag` — the pill at the card's top-left (`Focus`, `Focus · OK does nothing`);
  - `pill` — the pill at the top-right (`Also in All`, `Reachable · OK does nothing`);
  - `bracket: 'sm'` — the small bracket 04 draws on the two non-runnable cards
    **even though they are not the focused card**. That is a review annotation
    ("this is the weak focus when reached"), not a focus state; without it 04
    cannot match its PNG.
- **`screen.variants: ['games']`** is the `mock.css` rule set on `.screen` that
  resizes the cards (420 × 236, title 30, sub 24) — the data does not carry sizes.
- **Artwork roots** (read-only, as in the frames): `/artwork/*` and `/wallpapers/*`
  resolve under `apps/web-launcher-mock/public/`, the top bar logo is
  `apps/web-launcher-mock/design-system/assets/logo_avatar.png`, and the frame
  wallpaper + veil come from the shared frame wrapper.
- `rows: []` + `empty` (12.0·3) is the only shape here with no rows: empty rows
  are hidden, so the renderer must draw no scroller at all.

## What was checked in Phase A

A throwaway Node check compared each fixture against the frame's HTML: caption
`spec`/`num`/`name`/`sentence` and `<title>` identical; row titles, `metaCount`,
card order, titles, artwork, `progress` widths, `badge`, `download`, `play`,
`inert`/`loading` classes, focused card, bracket size and `.weak`, and the
`flag`/`pill`/`same`/`inert-tag` texts all equal. Nothing was compared against
the PNGs yet — that is Phase B's export + pixel diff.
