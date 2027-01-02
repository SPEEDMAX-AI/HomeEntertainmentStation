// Frame 12a-settings-lock - the v0.2 Settings home (v0.2 · 12a).
//
// Data only: no markup, no components. The accepted 12.0·12 rows, then Devices
// and, last, Lock screen with its state. `tag` is the review pill the frame
// hangs above a row (`v0.2 · opens 110` points at the lock settings page); it
// is an annotation, not UI.

export const frame = {
  file: '12a-settings-lock.html',
  png: '12a-settings-lock.png',
  title: 'v0.2 · 12a Settings — with Lock screen',

  caption: {
    pill: 'SPEC',
    num: 'v0.2 · 12a',
    screenName: 'Settings — with Lock screen',
    note: 'The v0.2 settings home: the accepted 12.0·12 plus Devices and, last, Lock screen with its state (Off by default).',
  },

  topBar: false,
  // 12a links mock.css + v02.css, as the hand-written frame does.
  sheets: ['v02'],

  heading: {
    kicker: 'Menu › Settings',
    title: 'Settings',
  },

  // Six rows: the four v0.1 rows, then Devices, then Lock screen with the state
  // the shell reports (`Off`).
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
    },
    {
      id: 'lock',
      icon: 'padlock',
      label: 'Lock screen',
      sub: 'Off',
      chevron: true,
      tag: 'v0.2 · opens 110',
    },
  ],
};
