// 12.0 · 1 Home — offline (D2).
// Data only: no markup, no components. Artwork paths follow the
// apps/web-launcher-mock/src/data/launcher.js idiom (public-relative);
// the wallpaper and its veil are the shared frame wrapper's business.

export const docTitle = '12.0 · 1 Home (offline)';

export const caption = {
  spec: 'SPEC',
  num: 'v0.1 · 12.0 · 1',
  name: 'Home — offline',
  sentence:
    'D2: hub offline. The cached snapshot is read-only — cards dim, OK does nothing, the top bar\'s status turns Offline. After 10 min the snapshot is dropped.',
};

// Frame variants from mock.css. Empty = the default home layout.
export const screen = { variants: [] };

export const topBar = {
  wordmark: 'Station',
  wordmarkDivider: false, // .tv-brand.plain: no right border, no tabs
  tabs: [],
  entries: [
    { id: 'search', label: 'Search' },
    { id: 'settings', label: 'Settings' },
  ],
  network: { state: 'offline', label: 'Offline' },
  clock: '21:15',
};

// Offline snapshot: every card is drawn inert (dim, OK does nothing).
// Card ids are the library item ids and are only unique inside their row
// (see 02-same-title for the same id in two rows).
export const rows = [
  {
    id: 'continue',
    kind: 'continue',
    title: 'Continue watching',
    metaCount: 5,
    cards: [
      {
        id: 'dune-part-two',
        title: 'Dune: Part Two',
        art: '/artwork/dune-part-two.jpg',
        state: 'inert',
        progress: 0.32,
        spec: { flag: 'Focus · OK does nothing' },
      },
      {
        id: 'the-last-of-us',
        title: 'The Last of Us',
        art: '/artwork/the-last-of-us.jpg',
        state: 'inert',
        progress: 0.68,
      },
      {
        id: 'the-batman',
        title: 'The Batman',
        art: '/artwork/the-batman.jpg',
        state: 'inert',
        progress: 0.61,
      },
      {
        id: 'interstellar',
        title: 'Interstellar',
        art: '/artwork/interstellar.jpg',
        state: 'inert',
        progress: 0.74,
      },
    ],
  },
  {
    id: 'recent-games',
    kind: 'recent',
    title: 'Recently played',
    metaCount: 4,
    cards: [
      {
        id: 'harbor-run',
        title: 'Harbor Run',
        art: '/artwork/hdmi-gaming.jpg',
        state: 'inert',
      },
      {
        id: 'the-batman',
        title: 'The Batman',
        art: '/artwork/the-batman.jpg',
        state: 'inert',
      },
      {
        id: 'night-signal',
        title: 'Night Signal',
        art: '/wallpapers/city.jpg',
        state: 'inert',
      },
      {
        id: 'still-water',
        title: 'Still Water',
        art: '/wallpapers/lake.jpg',
        state: 'inert',
      },
    ],
  },
  {
    id: 'all',
    kind: 'discovery',
    title: 'All',
    metaCount: 42,
    cards: [
      {
        id: 'interstellar',
        title: 'Interstellar',
        art: '/artwork/interstellar.jpg',
        state: 'inert',
      },
      {
        id: 'dune-part-two',
        title: 'Dune: Part Two',
        art: '/artwork/dune-part-two.jpg',
        state: 'inert',
      },
      {
        id: 'the-last-of-us',
        title: 'The Last of Us',
        art: '/artwork/the-last-of-us.jpg',
        state: 'inert',
      },
      {
        id: 'the-batman',
        title: 'The Batman',
        art: '/artwork/the-batman.jpg',
        state: 'inert',
      },
    ],
  },
];

// Empty state frames carry their entry here instead of rows.
export const empty = null;

// Focus key is row-scoped: `${rowId}:${cardId}`. The snapshot is read-only,
// so the focused card takes the weak bracket and the confirm key does nothing.
export const focus = {
  target: { rowId: 'continue', cardId: 'dune-part-two' },
  strength: 'weak',
  ok: 'none',
};
