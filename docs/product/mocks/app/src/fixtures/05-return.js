// Frame fixture - data only. No markup, no classes, no sizes.
//
// 12.0 · 5 Return: Back from playback lands focus on the item that was playing,
// in the row it came from - The Last of Us, in Continue watching, never another
// row or copy. One top bar over three content rows.
//
// The three rows are this still's own snapshot: Continue watching is 4 here and
// 5 on 15-quick-menu, and only this frame draws the All row.
export default {
  id: '05-return',
  documentTitle: '12.0 · 5 Return',
  view: 'rows',
  caption: {
    tag: 'SPEC',
    num: 'v0.1 · 12.0 · 5',
    name: 'Return',
    note: 'Back from playback: focus lands on the item that was playing, in the row it came from. Never another row or copy.',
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
        meta: 4,
        cards: [
          { art: 'artwork/dune-part-two.jpg', title: 'Dune: Part Two', progress: 32 },
          { art: 'artwork/the-last-of-us.jpg', title: 'The Last of Us', progress: 68, focus: { id: 'continue-watching/the-last-of-us', flag: 'Focus' } },
          { art: 'artwork/the-batman.jpg', title: 'The Batman', progress: 61 },
          { art: 'artwork/interstellar.jpg', title: 'Interstellar', progress: 74 },
        ],
      },
      {
        title: 'Recently played',
        meta: 3,
        cards: [
          { art: 'artwork/hdmi-gaming.jpg', title: 'Harbor Run' },
          { art: 'artwork/the-batman.jpg', title: 'The Batman' },
          { art: 'wallpapers/city.jpg', title: 'Night Signal' },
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
