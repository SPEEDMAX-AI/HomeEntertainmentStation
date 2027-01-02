// Frame 70a-settings-devices - the v0.2 Settings home before Lock screen
// (v0.2 · 70a).
//
// Data only: no markup, no components. Five rows: the accepted 12.0·12 rows
// plus `Devices`, last. It is a device entry, not a content source - hence the
// `opens 70` pill (frame 70-android-tv-found).

export const frame = {
  file: '70a-settings-devices.html',
  png: '70a-settings-devices.png',
  title: 'v0.2 · 70a Settings — Devices row',

  caption: {
    pill: 'SPEC',
    num: 'v0.2 · 70a',
    screenName: 'Settings — Devices',
    note: 'Devices, the fifth row (a device entry, not a content source). Once Lock screen lands the v0.2 settings home is 12a, six rows.',
  },

  topBar: false,
  // 70a links mock.css + v02.css, as the hand-written frame does.
  sheets: ['v02'],

  heading: {
    kicker: 'Menu › Settings',
    title: 'Settings',
  },

  rows: [
    {
      id: 'sources',
      icon: 'folder',
      label: 'Content sources',
      sub: 'Movie folders on this box',
      chevron: true,
      focus: true,
      flag: 'Focus',
    },
    {
      id: 'appearance',
      icon: 'sliders',
      label: 'Appearance',
      sub: 'Theme, wallpaper, icons',
      chevron: true,
    },
    {
      id: 'plugins',
      icon: 'plug',
      label: 'Plugins',
      sub: 'One sample plugin installed',
      chevron: true,
    },
    {
      id: 'apps',
      icon: 'grid',
      label: 'Apps',
      sub: 'Not on the home screen',
      chevron: true,
    },
    {
      id: 'devices',
      icon: 'tv',
      label: 'Devices',
      sub: 'Android TV on this network',
      chevron: true,
      tag: 'v0.2 · opens 70',
    },
  ],
};
