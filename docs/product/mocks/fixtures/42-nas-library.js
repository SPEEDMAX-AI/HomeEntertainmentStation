// Data-only fixture for docs/product/mocks/42-nas-library.html (SPEC v0.2 · 42).
// Plain data — no markup, no components, no styling decisions. One row per connected NAS
// folder; the cards are the same poster cards as the local library.

export const caption = {
  pill: 'SPEC',
  num: 'v0.2 · 42',
  screenName: 'NAS library',
  em: 'v0.2 — a NAS directory is another content source: one row per connected folder, same cards as the local library. Assumption: page.',
};

export const screen = { layout: 'default' };

export const topBar = {
  brand: 'Station',
  search: { label: 'Search' },
  settings: { label: 'Settings' },
  net: { state: 'online', label: 'Online' },
  clock: '21:15',
};

// Page head: the source's own name, one review tag beside it, and the summary line under it.
export const page = {
  title: 'nas-01',
  specTag: 'Source, not a file browser',
  sub: 'SMB share · 2 folders connected · the files stay on the share',
};

// One focus per screen: the first card of the first folder row.
export const focusFlag = 'Focus';

export const rows = [
  {
    id: 'nas-01-media-movies',
    kind: 'CONTENT',
    title: 'Movies',
    meta: 128,
    // The row's source path is a review tag only — the frames never put a path in a title.
    specTag: 'nas-01 › media › movies',
    cards: [
      { id: 'dune-part-two', kind: 'poster', title: 'Dune: Part Two', art: '/artwork/dune-part-two.jpg', focus: true },
      { id: 'the-last-of-us', kind: 'poster', title: 'The Last of Us', art: '/artwork/the-last-of-us.jpg' },
      { id: 'the-batman', kind: 'poster', title: 'The Batman', art: '/artwork/the-batman.jpg' },
      { id: 'interstellar', kind: 'poster', title: 'Interstellar', art: '/artwork/interstellar.jpg' },
      { id: 'night-signal', kind: 'poster', title: 'Night Signal', art: '/wallpapers/city.jpg' },
    ],
  },
  {
    id: 'nas-01-media-family',
    kind: 'CONTENT',
    title: 'Family',
    meta: 42,
    specTag: 'nas-01 › media › family',
    cards: [
      { id: 'still-water', kind: 'poster', title: 'Still Water', art: '/wallpapers/lake.jpg' },
      { id: 'harbor-run', kind: 'poster', title: 'Harbor Run', art: '/artwork/hdmi-gaming.jpg' },
      { id: 'match-day', kind: 'poster', title: 'Match Day', art: '/artwork/hdmi-sports.jpg' },
    ],
  },
];

// Footer hint: the way to add another folder on the same share.
export const hint = 'Another folder on this share is added in Settings › Content sources — the same folder picker as for a local folder.';
