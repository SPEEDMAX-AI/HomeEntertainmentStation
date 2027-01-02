// Frame fixture - data only. No markup, no classes, no sizes.
//
// 12.0 · 3 No source connected: every row is empty, empty rows are hidden, so
// there are no rows at all and the screen is the one focusable entry card.
//
// Needs a view the app does not have yet - `empty` (empty-state entry card).
// The shape of `screen.empty` here is a proposal; see DEMAND-a.md.
export default {
  id: '03-no-sources',
  documentTitle: '12.0 · 3 No sources',
  view: 'empty',
  caption: {
    tag: 'SPEC',
    num: 'v0.1 · 12.0 · 3',
    name: 'No sources',
    note: "No source connected. Empty rows are hidden. Copy is the hub's slot strings; the OK hint is on screen, not only in this strip.",
  },
  screen: {
    topBar: {
      wordmark: 'Station',
      search: {},
      settings: {},
      net: { online: true },
      clock: '21:15',
    },
    rows: [],
    empty: {
      title: 'Add content',
      body: 'No movie folder is connected yet.',
      hint: 'Press OK to open Settings › Content sources.',
      focus: true,
      flag: 'Focus',
    },
  },
};
