// Frame 12-settings - the Settings home (v0.1 · 12.0 · 12).
//
// Data only: no markup, no components. Every string, row order and flag below
// is what docs/product/mocks/12-settings.html writes and what the .png beside
// it renders. How a row is drawn is the shared layer's business - this file
// only says what the row is.

export const frame = {
  file: '12-settings.html',
  png: '12-settings.png',
  title: 'Settings',

  caption: {
    pill: 'SPEC',
    num: 'v0.1 · 12.0 · 12',
    screenName: 'Settings',
    note: "The quick menu's Settings row opens this. Content sources (12.0·7) and Appearance (12.0·8) are its sub-pages; Apps is the hidden entry (F-09).",
  },

  // Settings pages carry no top bar, so the screen starts higher
  // (mock.css `.screen.bare`).
  topBar: false,
  // Extra sheets the hand-written frame links besides mock.css.
  sheets: [],

  heading: {
    kicker: 'Menu › Settings',
    title: 'Settings',
  },

  // Four rows. Every row opens a page (`chevron` draws the `›` at the right
  // end) and carries an icon, a label and a second line from the shell.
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
  ],
};
