// Frame fixture - data only. No markup, no classes, no sizes.
//
// Shape as 01-home.js. 08-appearance is the only frame in the set that draws
// the swatch picker, the two-column `.layout` shell and the preview panel, so
// it is its own view (see DEMAND-batch-e.md).
//
// A choice tile's preview is named by `preview`, ChoiceTile's discriminant
// (API.md §4):
//   dark | light   the two themes
//   image          a built-in wallpaper, art in `image`
//   glyphs         one icon set, named in `glyphs`
//   own            the add-your-own-image tile
// `selected` is the datum behind the accent dot; `detail` is the small line
// under the tile's name. One tile takes focus: `focus: true` with a sibling
// `flag` (API.md §8.A1).
//
// Note the two `preview` keys at different depths: a choice's `preview` is the
// swatch kind, `screen.preview` is the right-hand preview panel.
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
    items: [
      {
        kind: 'group',
        id: 'theme',
        title: 'Theme',
        items: [
          {
            id: 'dark',
            preview: 'dark',
            label: 'Dark',
            selected: true,
            detail: 'Default',
            focus: true,
            flag: 'Focus',
          },
          {
            id: 'light',
            preview: 'light',
            label: 'Light',
          },
        ],
      },
      {
        kind: 'group',
        id: 'wallpaper',
        title: 'Wallpaper',
        items: [
          {
            id: 'mosaic',
            preview: 'image',
            image: 'assets/wallpapers/wallpaper-mosaic.png',
            label: 'Mosaic',
            selected: true,
            detail: 'Default (v0.2)',
          },
          {
            id: 'red',
            preview: 'image',
            image: 'assets/wallpapers/wallpaper-crop.jpg',
            label: 'Red',
          },
          {
            id: 'cobalt',
            preview: 'image',
            image: 'assets/wallpapers/wallpaper-cobalt.jpg',
            label: 'Cobalt',
          },
          {
            id: 'pale',
            preview: 'image',
            image: 'assets/wallpapers/wallpaper-light.jpg',
            label: 'Pale',
          },
          {
            id: 'own-wallpaper',
            preview: 'own',
            label: 'Your own image',
          },
        ],
        hint: { text: 'Titles and focus brackets are always drawn above the wallpaper.' },
      },
      {
        kind: 'group',
        id: 'icons',
        title: 'Icons',
        items: [
          {
            id: 'set-a',
            preview: 'glyphs',
            glyphs: 'set-a',
            label: 'Set A',
            selected: true,
            detail: 'Default',
          },
          {
            id: 'set-b',
            preview: 'glyphs',
            glyphs: 'set-b',
            label: 'Set B',
          },
          {
            id: 'own-icons',
            preview: 'own',
            label: 'Your own image',
          },
        ],
        hint: { text: 'Source · Content row · Settings entry — the same three icons in every set. Never app icons.' },
      },
    ],
    // One secondary button under the last group. Nothing is focused there.
    action: { label: 'Restore defaults' },
    // The right column is what this page changes: its backdrop is the wallpaper
    // the page has selected (Mosaic, the v0.2 factory default), not the frame's
    // own crop.
    preview: {
      kicker: 'Preview',
      backdrop: 'assets/wallpapers/wallpaper-mosaic.png',
      card: { art: 'artwork/the-last-of-us.jpg', title: 'The Last of Us' },
    },
  },
};
