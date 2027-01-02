// Frame fixture - data only. No markup, no classes, no sizes.
//
// 12.0 · 3 No source connected: every row is empty and empty rows are hidden,
// so `rows` is empty and the screen is the one focusable entry card. Copy is
// the hub's three slot strings; the OK hint is on screen, not only in the strip.
// The rows view draws `screen.empty` when there are no rows (API §7 pass 1).
export default {
  id: '03-no-sources',
  documentTitle: '12.0 · 3 No sources',
  view: 'rows',
  sheets: [],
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
      focus: { id: 'add-content', flag: 'Focus' },
    },
  },
};
