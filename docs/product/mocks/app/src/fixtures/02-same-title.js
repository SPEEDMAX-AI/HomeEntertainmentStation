// Frame fixture - data only. No markup, no classes, no sizes.
//
// 12.0 · 2 One item in two rows: `Dune: Part Two` sits in Continue watching and
// in All. Focus is data on the card that draws it and its id carries the row:
// the Continue watching copy is `continue-watching/dune-part-two`, the All copy
// carries no focus, only the `same` pill naming the row it also sits in.
export default {
  id: '02-same-title',
  documentTitle: '12.0 · 2 Same item in two rows',
  view: 'rows',
  caption: {
    tag: 'SPEC',
    num: 'v0.1 · 12.0 · 2',
    name: 'Same item in two rows',
    note: 'One item in two rows is legal: the focus id carries its row id. Focus stays on its own card, never jumping to the other copy.',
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
          { art: 'artwork/dune-part-two.jpg', title: 'Dune: Part Two', progress: 32, focus: { id: 'continue-watching/dune-part-two', flag: 'Focus' }, same: 'Also in All' },
          { art: 'artwork/the-last-of-us.jpg', title: 'The Last of Us', progress: 68 },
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
          { art: 'artwork/dune-part-two.jpg', title: 'Dune: Part Two', same: 'Also in Continue watching' },
          { art: 'artwork/the-last-of-us.jpg', title: 'The Last of Us' },
          { art: 'artwork/the-batman.jpg', title: 'The Batman' },
        ],
      },
    ],
  },
};
