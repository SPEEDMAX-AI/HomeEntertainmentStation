// 12.0 · 3 No sources.
// Data only: no markup, no components. Empty rows are hidden, so `rows` is
// empty and the whole screen is the one focusable entry card.

export const docTitle = '12.0 · 3 No sources';

export const caption = {
  spec: 'SPEC',
  num: 'v0.1 · 12.0 · 3',
  name: 'No sources',
  sentence:
    'No source connected. Empty rows are hidden. Copy is the hub\'s slot strings; the OK hint is on screen, not only in this strip.',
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

// No source connected: every row is empty, and empty rows are hidden.
export const rows = [];

// The empty state is the hub's three slot strings, in a focusable panel.
export const empty = {
  id: 'add-content',
  title: 'Add content',
  body: 'No movie folder is connected yet.',
  hint: 'Press OK to open Settings › Content sources.',
  spec: { flag: 'Focus' },
};

export const focus = {
  target: { entry: 'add-content' },
  strength: 'strong',
  ok: { route: 'settings/content-sources' },
};
