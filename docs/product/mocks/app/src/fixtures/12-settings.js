// Frame fixture - data only. No markup, no classes, no sizes.
//
// 12-settings (v0.1 · 12.0 · 12) - the Settings home. The quick menu's Settings
// row opens it; Content sources (12.0·7) and Appearance (12.0·8) are its
// sub-pages, Apps is the hidden entry (F-09).
//
// `view: 'settings'` (API.md §3/§9): bare screen, `page` is PageHead's kicker +
// title, `items` is the row list. `icon` is a glyph id this family resolves -
// the settings family's own glyphs live in components/settings/icons.jsx.
export default {
  id: '12-settings',
  documentTitle: 'Settings',
  view: 'settings',
  sheets: [],
  caption: {
    tag: 'SPEC',
    num: 'v0.1 · 12.0 · 12',
    name: 'Settings',
    note: "The quick menu's Settings row opens this. Content sources (12.0·7) and Appearance (12.0·8) are its sub-pages; Apps is the hidden entry (F-09).",
  },
  screen: {
    variant: 'bare',
    topBar: null,
    page: { kicker: 'Menu › Settings', title: 'Settings' },
    items: [
      {
        variant: 'set-row',
        icon: 'folder',
        label: 'Content sources',
        sub: 'Movie folders on this box',
        go: '›',
        focus: true,
        flag: 'Focus',
      },
      {
        variant: 'set-row',
        icon: 'appearance',
        label: 'Appearance',
        sub: 'Theme, wallpaper, icons',
        go: '›',
      },
      {
        variant: 'set-row',
        icon: 'plug',
        label: 'Plugins',
        sub: 'One sample plugin installed',
        go: '›',
      },
      {
        variant: 'set-row',
        icon: 'apps',
        label: 'Apps',
        sub: 'Not on the home screen',
        go: '›',
      },
    ],
  },
};
