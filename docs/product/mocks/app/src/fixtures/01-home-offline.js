// Frame fixture - data only. No markup, no classes, no sizes.
//
// 12.0 · 1 (D2) Home while the hub is offline: the cached snapshot draws
// read-only, so every card is `inert` (dim, OK does nothing) and the focused
// card keeps the weak ring. Same rows as 01-home, fewer cards, no plugin tab.
export default {
  id: '01-home-offline',
  documentTitle: '12.0 · 1 Home (offline)',
  view: 'rows',
  sheets: [],
  caption: {
    tag: 'SPEC',
    num: 'v0.1 · 12.0 · 1',
    name: 'Home — offline',
    note: "D2: hub offline. The cached snapshot is read-only — cards dim, OK does nothing, the top bar's status turns Offline. After 10 min the snapshot is dropped.",
  },
  screen: {
    topBar: {
      wordmark: 'Station',
      search: {},
      settings: {},
      net: { online: false },
      clock: '21:15',
    },
    rows: [
      {
        title: 'Continue watching',
        meta: 5,
        cards: [
          { art: 'artwork/dune-part-two.jpg', title: 'Dune: Part Two', progress: 32, inert: true, weak: true, focus: { id: 'continue:dune-part-two', flag: 'Focus · OK does nothing' } },
          { art: 'artwork/the-last-of-us.jpg', title: 'The Last of Us', progress: 68, inert: true },
          { art: 'artwork/the-batman.jpg', title: 'The Batman', progress: 61, inert: true },
          { art: 'artwork/interstellar.jpg', title: 'Interstellar', progress: 74, inert: true },
        ],
      },
      {
        title: 'Recently played',
        meta: 4,
        cards: [
          { art: 'artwork/hdmi-gaming.jpg', title: 'Harbor Run', inert: true },
          { art: 'artwork/the-batman.jpg', title: 'The Batman', inert: true },
          { art: 'wallpapers/city.jpg', title: 'Night Signal', inert: true },
          { art: 'wallpapers/lake.jpg', title: 'Still Water', inert: true },
        ],
      },
      {
        title: 'All',
        meta: 42,
        cards: [
          { art: 'artwork/interstellar.jpg', title: 'Interstellar', inert: true },
          { art: 'artwork/dune-part-two.jpg', title: 'Dune: Part Two', inert: true },
          { art: 'artwork/the-last-of-us.jpg', title: 'The Last of Us', inert: true },
          { art: 'artwork/the-batman.jpg', title: 'The Batman', inert: true },
        ],
      },
    ],
  },
};
