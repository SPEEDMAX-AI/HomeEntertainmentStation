// Frame fixture - data only. No markup, no classes, no colour, no font size,
// no radius.
//
// 64-films-series-rows (v0.3 · 64): the two home rows R6 #3 asked for. Films and
// Series sit on the home right after `Recently played` (order in
// design-system/ROW-TITLES.md), both **Top 12, newest first**, and neither ends
// in a viewAll card: the `All` row at the foot of the home is the whole library.
//
// Card shapes: a film is the standard 16:9 row card (as on 01/50); a series is
// the 2:3 poster tile the wall uses (`artVariant: 'poster'`, a `crops/2x3-*`
// cut), 236 px wide in a row - `.scroller.posters` in media.css. Same Card
// component for both; focus is on the first series, the row whose card shape is
// new (API.md §8 A1).
//
// `meta` is the hub's own count for the row, not the number of cards drawn.
export default {
  id: '64-films-series-rows',
  documentTitle: 'v0.3 · 64 Films and Series rows',
  view: 'rows',
  sheets: ['media'],
  caption: {
    tag: 'SPEC',
    num: 'v0.3 · 64',
    name: 'Films and Series rows',
    note: 'v0.3 — two new home rows after Recently played: Films (16:9 card) and Series (2:3 poster), Top 12 newest first, no viewAll. The live rows follow, capped.',
  },
  screen: {
    topBar: {
      wordmark: 'Station',
      search: {},
      settings: {},
      net: { online: true },
      clock: '21:15',
    },
    rows: [
      {
        title: 'Films',
        // the hub's count: films in the library, not the twelve the row draws
        meta: 42,
        specTag: 'Top 12 · newest first',
        cards: [
          { art: 'artwork/dune-part-two.jpg', title: 'Dune: Part Two' },
          { art: 'artwork/the-batman.jpg', title: 'The Batman' },
          { art: 'artwork/interstellar.jpg', title: 'Interstellar' },
          { art: 'wallpapers/city.jpg', title: 'Night Signal' },
          { art: 'wallpapers/lake.jpg', title: 'Still Water' },
        ],
      },
      {
        title: 'Series',
        meta: 18,
        specTag: 'Top 12 · newest first · 2:3 poster',
        container: 'scroller posters',
        cards: [
          {
            art: 'crops/2x3-original-1.jpg',
            artVariant: 'poster',
            title: 'Borrowed Light',
            focus: { id: 'series/borrowed-light', flag: 'Focus' },
          },
          { art: 'crops/2x3-original-2.jpg', artVariant: 'poster', title: 'Ashfall' },
          { art: 'crops/2x3-original-3.jpg', artVariant: 'poster', title: 'Low Tide' },
          { art: 'crops/2x3-original-4.jpg', artVariant: 'poster', title: 'Second Sun' },
          { art: 'crops/2x3-original-5.jpg', artVariant: 'poster', title: 'Quiet Hours' },
        ],
      },
    ],
  },
};
