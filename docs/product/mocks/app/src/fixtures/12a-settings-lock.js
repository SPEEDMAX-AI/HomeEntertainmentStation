// Frame fixture - data only. No markup, no classes, no sizes.
//
// 12a-settings-lock (v0.2 · 12a) - the v0.2 Settings home: the accepted 12.0·12
// plus Devices and, last, Lock screen with its state (`Off` by default). Six
// rows, in this order. The frame links v02.css for the row it added.
//
// `tag` is the row's spec-tag annotation; it sits above the row's right end
// (mock.css `.spec-tag`), so the fixture writes only its words.
export default {
  id: '12a-settings-lock',
  documentTitle: 'v0.2 · 12a Settings — with Lock screen',
  view: 'settings',
  sheets: ['v02'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 12a',
    name: 'Settings — with Lock screen',
    note: 'The v0.2 settings home: the accepted 12.0·12 plus Devices and, last, Lock screen with its state (Off by default).',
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
        focus: { id: 'sources', flag: 'Focus' },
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
      {
        variant: 'set-row',
        icon: 'tv',
        label: 'Devices',
        sub: 'Android TV on this network',
        go: '›',
      },
      {
        variant: 'set-row',
        tag: 'v0.2 · opens 110',
        icon: 'lock',
        label: 'Lock screen',
        sub: 'Off',
        go: '›',
      },
    ],
  },
};
