// Frame fixture - data only. No markup, no classes, no sizes.
//
// 12.0 · 11 Search - keyboard: the same query box with the caret, and the frame's
// own alphabet grid (PRD 14 - Linux has no IME). The words are
// ../11-search-keyboard.html's.
//
// `keyGrid` carries the focused key only. The alphabet, the row stagger and the
// key spans live in components/search/KeyGrid.jsx: it is one fixed grid, not
// per-frame content, the same way the top bar's Search and Settings labels are
// the bar's and not the fixture's.
export default {
  id: '11-search-keyboard',
  documentTitle: 'Search — keyboard',
  view: 'search',
  caption: {
    tag: 'SPEC',
    num: 'v0.1 · 12.0 · 11',
    name: 'Search — keyboard',
    note: 'Linux has no IME, so search carries its own alphabet grid (PRD 14). It types search words only — never an address, a path or a password.',
  },
  screen: {
    topBar: { search: { active: true }, clock: '21:15' },
    // Caret on: focus is still in the field, typing.
    query: { text: 'last', caret: true },
    // Focus is on the first letter; the grid draws the light pill and brackets.
    keyGrid: { focus: { id: 'key:q', flag: 'Focus' } },
  },
};
