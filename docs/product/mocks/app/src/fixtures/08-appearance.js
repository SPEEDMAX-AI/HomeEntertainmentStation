// Frame fixture - data only. No markup, no classes, no sizes.
//
// Shape as 01-home.js. 08-appearance is the only frame in the set that draws
// the swatch picker, the two-column `.layout` shell and the preview panel, so
// it is its own view (see DEMAND-batch-e.md).
//
// A choice tile's preview is named by `swatch`:
//   dark | light   the two themes (`.themeswatch`)
//   image          a built-in wallpaper, art in `image` (`.swatch`)
//   glyphs         one icon set, named in `glyphs` (`.glyphs`)
//   own            the add-your-own-image tile (`.swatch.own`)
// `selected` is the datum behind the accent dot; `detail` is the small line
// under the tile's name.
export default {
  id: '08-appearance',
  documentTitle: '12.0 · 8 Appearance',
  view: 'appearance',
  caption: {
    tag: 'SPEC',
    num: 'v0.1 · 12.0 · 8',
    name: 'Appearance',
    note: 'Theme swaps the visual set, not the layout. Four built-in wallpapers now; Mosaic is the factory default (v0.2). Icons = source / row / Settings entry.',
  },
  screen: {
    variant: 'bare',
    topBar: null,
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
    action: { label: 'Restore defaults', variant: 'secondary' },
    // The right column shows one home-row card at the preview's own size. Its
    // backdrop is the frame wallpaper, not the selected one.
    preview: {
      kicker: 'Preview',
      card: { art: 'artwork/the-last-of-us.jpg', title: 'The Last of Us' },
    },
  },
};
