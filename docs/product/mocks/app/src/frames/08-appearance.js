// Frame 08-appearance - the Appearance page (v0.1 · 12.0 · 8).
//
// Data only: no markup, no components. Three groups of swatch tiles, one
// action, one preview panel. A tile's `swatch` says what kind of preview it
// draws - `dark` / `light` (the two themes), `image` (a built-in wallpaper),
// `glyphs` (an icon set) or `own` (the add-your-own-image tile). `selected` is
// the datum behind the accent dot the product confirmed; `detail` is the small
// line under the label.

export const frame = {
  file: '08-appearance.html',
  png: '08-appearance.png',
  title: '12.0 · 8 Appearance',

  caption: {
    pill: 'SPEC',
    num: 'v0.1 · 12.0 · 8',
    screenName: 'Appearance',
    note: 'Theme swaps the visual set, not the layout. Four built-in wallpapers now; Mosaic is the factory default (v0.2). Icons = source / row / Settings entry.',
  },

  topBar: false,
  sheets: [],

  heading: {
    kicker: 'Settings',
    title: 'Appearance',
  },

  groups: [
    {
      id: 'theme',
      title: 'Theme',
      choices: [
        {
          id: 'dark',
          swatch: 'dark',
          label: 'Dark',
          selected: true,
          detail: 'Default',
          focus: true,
          flag: 'Focus',
        },
        {
          id: 'light',
          swatch: 'light',
          label: 'Light',
        },
      ],
    },
    {
      id: 'wallpaper',
      title: 'Wallpaper',
      choices: [
        {
          id: 'mosaic',
          swatch: 'image',
          image: 'assets/wallpapers/wallpaper-mosaic.png',
          label: 'Mosaic',
          selected: true,
          detail: 'Default (v0.2)',
        },
        {
          id: 'red',
          swatch: 'image',
          image: 'assets/wallpapers/wallpaper-crop.jpg',
          label: 'Red',
        },
        {
          id: 'cobalt',
          swatch: 'image',
          image: 'assets/wallpapers/wallpaper-cobalt.jpg',
          label: 'Cobalt',
        },
        {
          id: 'pale',
          swatch: 'image',
          image: 'assets/wallpapers/wallpaper-light.jpg',
          label: 'Pale',
        },
        {
          id: 'own-wallpaper',
          swatch: 'own',
          label: 'Your own image',
        },
      ],
      hint: 'Titles and focus brackets are always drawn above the wallpaper.',
    },
    {
      id: 'icons',
      title: 'Icons',
      choices: [
        {
          id: 'set-a',
          swatch: 'glyphs',
          glyphs: 'set-a',
          label: 'Set A',
          selected: true,
          detail: 'Default',
        },
        {
          id: 'set-b',
          swatch: 'glyphs',
          glyphs: 'set-b',
          label: 'Set B',
        },
        {
          id: 'own-icons',
          swatch: 'own',
          label: 'Your own image',
        },
      ],
      hint: 'Source · Content row · Settings entry — the same three icons in every set. Never app icons.',
    },
  ],

  // One secondary button under the last group. Nothing is focused there.
  action: { id: 'restore', label: 'Restore defaults', variant: 'secondary' },

  // The right column shows the same card the home row draws, at the preview's
  // own size. Its backdrop is the frame wallpaper, not the selected one.
  preview: {
    kicker: 'Preview',
    card: { art: 'artwork/the-last-of-us.jpg', title: 'The Last of Us' },
  },
};
