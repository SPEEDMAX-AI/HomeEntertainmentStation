// Frame fixture - data only. No markup, no classes, no sizes.
//
// 07-movie-folders-empty (v0.1 · 12.0 · 7) - Content sources with no source. This
// is where `Add content` on 12.0·3 lands: no source rows, no group, and the focus
// is already on `Add folder`.
//
// `view: 'settings'` per API.md §3 - the same page as 07-movie-folders.js with
// the group gone, so `items` holds one row and there is no hint. The page carries
// no empty-state sentence of its own: that wording stays on 12.0·3.
export default {
  id: '07-movie-folders-empty',
  documentTitle: '12.0 · 7 Content sources — no source',
  view: 'settings',
  sheets: [],
  caption: {
    tag: 'SPEC',
    num: 'v0.1 · 12.0 · 7',
    name: 'Content sources — no source',
    note: 'Where Add content on 12.0·3 lands: no source rows, focus already on Add folder. The empty-state wording stays on 12.0·3.',
  },
  screen: {
    variant: 'bare',
    topBar: null,
    breadcrumb: 'Settings',
    pageTitle: 'Content sources',
    items: [
      {
        variant: 'set-row',
        standalone: true,
        icon: 'folder-plus',
        label: 'Add folder',
        sub: 'Choose from folders the hub can see',
        go: '›',
        focus: { id: 'add-folder', flag: 'Focus' },
      },
    ],
  },
};
