// 12.0 · 4 Game states.
// Data only: no markup, no components. `screen.variants` carries the games
// card size (420 x 236, title 30, sub 24) from mock.css `.screen.games`.

export const docTitle = '12.0 · 4 Game states';

export const caption = {
  spec: 'SPEC',
  num: 'v0.1 · 12.0 · 4',
  name: 'Game states',
  sentence:
    'Only the installed card starts; OK does nothing on the other two. Non-runnable cards dim, get a short badge and the smaller half-strength bracket.',
};

export const screen = { variants: ['games'] };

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

// Three states of one card type: installed (starts), not installed (inert),
// downloading (loading). Only the installed card carries `play` and `ok`.
// The two non-runnable cards draw the small bracket in this frame even though
// they are not the focused card (`spec.bracket`) - that is the frame's
// review annotation for "this is the weak focus when reached".
export const rows = [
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
        play: true,
        ok: 'launch',
        spec: { flag: 'Focus' },
      },
      {
        id: 'dust-circuit',
        title: 'Dust Circuit',
        art: '/wallpapers/lake.jpg',
        state: 'inert',
        ok: 'none',
        badge: 'Not installed',
        spec: { bracket: 'sm', pill: 'Reachable · OK does nothing' },
      },
      {
        id: 'pale-circuit',
        title: 'Pale Circuit',
        art: '/wallpapers/city.jpg',
        state: 'loading',
        ok: 'none',
        badge: 'Downloading 42%',
        download: 0.42,
        spec: { bracket: 'sm' },
      },
    ],
  },
];

export const empty = null;

export const focus = {
  target: { rowId: 'recent-games', cardId: 'harbor-run' },
  strength: 'strong',
  ok: 'launch',
};
