// Frame fixture - data only. No markup, no classes, no sizes.
//
// 70a-settings-devices (v0.2 · 70a) - the v0.2 Settings home before Lock screen
// landed: the accepted 12.0·12 plus Devices as the fifth row (a device entry, not
// a content source). Once Lock screen lands this page is 12a, six rows.
export default {
  id: '70a-settings-devices',
  documentTitle: 'v0.2 · 70a Settings — Devices row',
  view: 'settings',
  sheets: ['v02'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 70a',
    name: 'Settings — Devices',
    note: 'Devices, the fifth row (a device entry, not a content source). Once Lock screen lands the v0.2 settings home is 12a, six rows.',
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
        tag: 'v0.2 · opens 70',
        icon: 'tv',
        label: 'Devices',
        sub: 'Android TV on this network',
        go: '›',
      },
    ],
  },
};
