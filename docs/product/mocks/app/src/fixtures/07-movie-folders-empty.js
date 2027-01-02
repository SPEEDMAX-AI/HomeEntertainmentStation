// Frame fixture - data only. No markup, no classes, no sizes.
//
// 07-movie-folders-empty (v0.1 · 12.0 · 7) - Content sources with no source. This
// is where `Add content` on 12.0·3 lands: no source rows, no group heading, no
// group hint, and the focus is already on `Add folder`.
//
// Same settings page as 07-movie-folders.js with the group absent. The page
// carries no empty-state sentence of its own - that wording stays on 12.0·3.
// See DEMAND-c.md G4 for the settings-page view this shape needs.
export default {
  id: '07-movie-folders-empty',
  documentTitle: '12.0 · 7 Content sources — no source',
  view: 'settings-page', // provisional name - see DEMAND-c.md
  caption: {
    tag: 'SPEC',
    num: 'v0.1 · 12.0 · 7',
    name: 'Content sources — no source',
    note: 'Where Add content on 12.0·3 lands: no source rows, focus already on Add folder. The empty-state wording stays on 12.0·3.',
  },
  screen: {
    variant: 'bare',
    topBar: null,
    caps: 'Settings',
    title: 'Content sources',
    // Zero sources: the group - its heading, its rows, its hint - is not drawn.
    group: null,
    rows: [
      {
        variant: 'set-row',
        standalone: true,
        icon: 'folder-plus',
        label: 'Add folder',
        sub: 'Choose from folders the hub can see',
        go: '›',
        focus: true,
        flag: 'Focus',
      },
    ],
  },
};
