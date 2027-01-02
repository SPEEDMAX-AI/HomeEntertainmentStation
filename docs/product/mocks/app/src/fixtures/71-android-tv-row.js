// Frame fixture - 71-android-tv-row (v0.2). Data only (API.md §1).
//
// The connected TV adds a normal v0.1 content row (CONTINUE / DISCOVERY, no new
// row kind) - not an app grid. `rows` draws it: RowHead with its count and, on
// the second row, the light `specTag` note in the heading flow; cards carry
// their own progress bars; focus sits on the first card of the second row.
export default {
  id: '71-android-tv-row',
  documentTitle: 'v0.2 · 71 Android TV connected — home row',
  view: 'rows',
  sheets: ['v02'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 71',
    name: 'Android TV — connected',
    note: 'Connected: the TV adds a normal v0.1 content row (CONTINUE / DISCOVERY, no new kind), not an app grid. A failed deeplink uses 12.0·6.',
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
        title: 'Continue watching',
        // the hub's count: five, though the frame draws four cards
        meta: 5,
        cards: [
          { art: 'artwork/dune-part-two.jpg', title: 'Dune: Part Two', progress: 32 },
          { art: 'artwork/the-last-of-us.jpg', title: 'The Last of Us', progress: 68 },
          { art: 'artwork/the-batman.jpg', title: 'The Batman', progress: 61 },
          { art: 'artwork/interstellar.jpg', title: 'Interstellar', progress: 74 },
        ],
      },
      {
        title: 'Watch next',
        meta: 4,
        specTag: 'From Living room TV · a v0.1 CONTINUE row, no new row kind',
        cards: [
          {
            art: 'artwork/hdmi-sports.jpg',
            title: 'Harbour Live',
            progress: 22,
            // row-scoped identity for content (API.md §8 A1)
            focus: { id: 'watch-next/harbour-live', flag: 'Focus' },
          },
          { art: 'wallpapers/city.jpg', title: 'Night Signal', progress: 55 },
          { art: 'wallpapers/lake.jpg', title: 'Still Water', progress: 12 },
          { art: 'artwork/hdmi-gaming.jpg', title: 'Final Whistle', progress: 40 },
        ],
      },
    ],
  },
};
