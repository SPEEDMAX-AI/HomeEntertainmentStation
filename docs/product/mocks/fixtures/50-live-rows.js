// Data-only fixture for docs/product/mocks/50-live-rows.html (SPEC v0.2 · 50).
// Plain data — no markup, no components, no styling decisions.
// HomeRow.kind = LIVE: one row per group, Favourites and Recent first, then a playlist
// group. A card is a channel: no poster art, so the art box carries the channel number
// (`live.number`) and a stroked TV icon; the second line is the hub's now and the bar its
// progress. Every row ends in its viewAll card.
//
// `now` is a two-case value: a programme the hub sent, or nothing known about it —
// the card still keeps its place and says so instead of leaving a hole.

export const caption = {
  pill: 'SPEC',
  num: 'v0.2 · 50',
  screenName: 'Live rows',
  em: "HomeRow.kind = LIVE: one row per group. Card = channel, second line is the hub's now, the bar is its progressMs. Favourites and Recent first.",
};

// `live-home`: three live rows plus the channel sub-line need the tighter scroller
// (live.css .screen.live-home .scroller) or the third row's second line lands under the
// caption strip.
export const screen = { layout: 'live-home' };

export const topBar = {
  brand: 'Station',
  search: { label: 'Search' },
  settings: { label: 'Settings' },
  net: { state: 'online', label: 'Online' },
  clock: '21:15',
};

// One focus per screen: the first channel card of the Favourites row.
export const focusFlag = 'Focus';

export const rows = [
  {
    id: 'favourites',
    kind: 'LIVE',
    title: 'Favourites',
    meta: 5,
    specTag: 'Live · one row per group · viewAll card ends each row',
    cards: [
      { id: 'ch-1', kind: 'channel', number: 1, title: 'News 24', now: { kind: 'programme', title: 'News at nine', progress: 55 }, focus: true },
      { id: 'ch-12', kind: 'channel', number: 12, title: 'Sport 1', now: { kind: 'programme', title: 'Harbour derby', progress: 30 } },
      { id: 'ch-20', kind: 'channel', number: 20, title: 'Cinema One', now: { kind: 'programme', title: 'Late feature', progress: 8 } },
      { id: 'ch-31', kind: 'channel', number: 31, title: 'Nature HD', now: { kind: 'programme', title: 'Rivers of the north', progress: 72 } },
      { id: 'view-all', kind: 'viewAll', title: 'All 5', count: 5 },
    ],
  },
  {
    id: 'recent',
    kind: 'LIVE',
    title: 'Recent',
    meta: 4,
    cards: [
      { id: 'ch-12', kind: 'channel', number: 12, title: 'Sport 1', now: { kind: 'programme', title: 'Harbour derby', progress: 30 } },
      { id: 'ch-1', kind: 'channel', number: 1, title: 'News 24', now: { kind: 'programme', title: 'News at nine', progress: 55 } },
      { id: 'ch-20', kind: 'channel', number: 20, title: 'Cinema One', now: { kind: 'programme', title: 'Late feature', progress: 8 } },
      { id: 'view-all', kind: 'viewAll', title: 'All 4', count: 4 },
    ],
  },
  {
    id: 'news',
    kind: 'LIVE',
    title: 'News',
    meta: 42,
    cards: [
      { id: 'ch-2', kind: 'channel', number: 2, title: 'World Desk', now: { kind: 'programme', title: 'Europe tonight', progress: 45 } },
      { id: 'ch-3', kind: 'channel', number: 3, title: 'Harbour News', now: { kind: 'programme', title: 'Tonight at six', progress: 63 } },
      // No EPG from the hub: no bar, second line says nothing is known and dims.
      { id: 'ch-4', kind: 'channel', number: 4, title: 'Weather Now', now: { kind: 'missing', text: 'No programme info' } },
      { id: 'ch-5', kind: 'channel', number: 5, title: 'Money Hour', now: { kind: 'programme', title: 'Markets close', progress: 20 } },
      { id: 'view-all', kind: 'viewAll', title: 'All 42', count: 42 },
    ],
  },
];
