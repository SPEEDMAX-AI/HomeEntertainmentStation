// Frame fixture - data only. No markup, no classes, no sizes.
//
// 12.0 · 11 Search: the top bar with Search open, the query box, and one result
// list that holds films and games together. The words and the two results are
// ../11-search.html's; the shape is SearchView.jsx (this batch owns it).
export default {
  id: '11-search',
  documentTitle: '12.0 · 11 Search',
  view: 'search',
  caption: {
    tag: 'SPEC',
    num: 'v0.1 · 12.0 · 11',
    name: 'Search',
    note: 'Search is a top-bar entry reachable with the D-pad; the remote Search key is only a shortcut. Movie and game share one result list.',
  },
  screen: {
    // Search is the open entry: the bar draws the accent dot under it.
    topBar: { search: { active: true }, clock: '21:15' },
    // The typed word. No caret on this frame - the D-pad has moved down to the
    // results; the keyboard frame is 11-search-keyboard.
    query: { text: 'last' },
    // One result row, films and games together; `meta` is the hub's count.
    row: {
      title: 'Results',
      meta: 2,
      cards: [
        {
          art: 'artwork/the-last-of-us.jpg',
          title: 'The Last of Us',
          kind: 'Movie',
          focus: { id: 'results/the-last-of-us', flag: 'Focus' },
        },
        { art: 'artwork/hdmi-gaming.jpg', title: 'Last Light', kind: 'Game' },
      ],
    },
  },
};
