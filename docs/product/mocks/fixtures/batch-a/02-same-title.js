// 12.0 · 2 Same item in two rows.
// Data only: no markup, no components. The point of this frame is the focus
// key: `Dune: Part Two` appears in `continue` and in `all`, and the focus key
// carries the row id, so focusing one copy never jumps to the other.

export const docTitle = '12.0 · 2 Same item in two rows';

export const caption = {
  spec: 'SPEC',
  num: 'v0.1 · 12.0 · 2',
  name: 'Same item in two rows',
  sentence:
    'One item in two rows is legal: the focus id carries its row id. Focus stays on its own card, never jumping to the other copy.',
};

export const screen = { variants: [] };

export const topBar = {
  wordmark: 'Station',
  wordmarkDivider: false,
  tabs: [],
  entries: [
    { id: 'search', label: 'Search' },
    { id: 'settings', label: 'Settings' },
  ],
  network: { state: 'online', label: 'Online' },
  clock: '21:15',
};

// `dune-part-two` is the same library item in `continue` and in `all`; each
// copy carries a right-hand spec pill naming the other row it also sits in.
export const rows = [
  {
    id: 'continue',
    kind: 'continue',
    title: 'Continue watching',
    metaCount: 4,
    cards: [
      {
        id: 'dune-part-two',
        title: 'Dune: Part Two',
        art: '/artwork/dune-part-two.jpg',
        state: 'ready',
        progress: 0.32,
        spec: { flag: 'Focus', pill: 'Also in All' },
      },
      {
        id: 'the-last-of-us',
        title: 'The Last of Us',
        art: '/artwork/the-last-of-us.jpg',
        state: 'ready',
        progress: 0.68,
      },
      {
        id: 'the-batman',
        title: 'The Batman',
        art: '/artwork/the-batman.jpg',
        state: 'ready',
        progress: 0.61,
      },
      {
        id: 'interstellar',
        title: 'Interstellar',
        art: '/artwork/interstellar.jpg',
        state: 'ready',
        progress: 0.74,
      },
    ],
  },
  {
    id: 'recent-games',
    kind: 'recent',
    title: 'Recently played',
    metaCount: 3,
    cards: [
      {
        id: 'harbor-run',
        title: 'Harbor Run',
        art: '/artwork/hdmi-gaming.jpg',
        state: 'ready',
      },
      {
        id: 'the-batman',
        title: 'The Batman',
        art: '/artwork/the-batman.jpg',
        state: 'ready',
      },
      {
        id: 'night-signal',
        title: 'Night Signal',
        art: '/wallpapers/city.jpg',
        state: 'ready',
      },
    ],
  },
  {
    id: 'all',
    kind: 'discovery',
    title: 'All',
    metaCount: 12,
    cards: [
      {
        id: 'interstellar',
        title: 'Interstellar',
        art: '/artwork/interstellar.jpg',
        state: 'ready',
      },
      {
        id: 'dune-part-two',
        title: 'Dune: Part Two',
        art: '/artwork/dune-part-two.jpg',
        state: 'ready',
        spec: { pill: 'Also in Continue watching' },
      },
      {
        id: 'the-last-of-us',
        title: 'The Last of Us',
        art: '/artwork/the-last-of-us.jpg',
        state: 'ready',
      },
      {
        id: 'the-batman',
        title: 'The Batman',
        art: '/artwork/the-batman.jpg',
        state: 'ready',
      },
    ],
  },
];

export const empty = null;

// Full-strength bracket on the first card of the first row.
export const focus = {
  target: { rowId: 'continue', cardId: 'dune-part-two' },
  strength: 'strong',
  ok: 'open',
};
