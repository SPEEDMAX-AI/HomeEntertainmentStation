// Frame fixture - data only. No markup, no class names, no colour, no font size, no radius.
//
// 10-plugin-off (v0.1 · 12.0 · 10): the same Home as 09-plugin-on with the
// plugin off - no tab bar (and so no brand divider), no widget, plain screen.
//
export default {
  id: '10-plugin-off',
  documentTitle: '12.0 · 10 Plugin off',
  view: 'rows',
  caption: {
    tag: 'SPEC',
    num: 'v0.1 · 12.0 · 10',
    name: 'Plugin off',
    note: 'Plugin off removes the tab and the widget. No plugin means no tab bar; Home is content rows only. Search is a top-bar item, not a tab.',
  },
  screen: {
    topBar: {
      wordmark: 'Station',
      brandDivider: false,
      tabs: [],
      search: {},
      settings: {},
      net: { online: true },
      clock: '21:15',
    },
    rows: [
      {
        title: 'Continue watching',
        meta: 5,
        cards: [
          { art: 'artwork/dune-part-two.jpg', title: 'Dune: Part Two', progress: 32 },
          { art: 'artwork/the-last-of-us.jpg', title: 'The Last of Us', progress: 68, focus: { id: 'continue-watching/the-last-of-us', flag: 'Focus' } },
          { art: 'artwork/the-batman.jpg', title: 'The Batman', progress: 61 },
          { art: 'artwork/interstellar.jpg', title: 'Interstellar', progress: 74 },
          { art: 'wallpapers/city.jpg', title: 'Night Signal', progress: 15 },
        ],
      },
      {
        title: 'Recently played',
        meta: 4,
        cards: [
          { art: 'artwork/hdmi-gaming.jpg', title: 'Harbor Run' },
          { art: 'artwork/the-batman.jpg', title: 'The Batman' },
          { art: 'wallpapers/city.jpg', title: 'Night Signal' },
          { art: 'wallpapers/lake.jpg', title: 'Still Water' },
        ],
      },
      {
        title: 'All',
        meta: 12,
        cards: [
          { art: 'artwork/interstellar.jpg', title: 'Interstellar' },
          { art: 'artwork/dune-part-two.jpg', title: 'Dune: Part Two' },
          { art: 'artwork/the-last-of-us.jpg', title: 'The Last of Us' },
          { art: 'artwork/the-batman.jpg', title: 'The Batman' },
        ],
      },
    ],
  },
};
