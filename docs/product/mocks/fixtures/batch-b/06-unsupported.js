// Fixture — frame 06-unsupported.html (12.0 · 6 Cannot play).
// Data only: no markup, no class names, no component imports.
// Two layers: the launcher, dimmed as a whole (wallpaper included), and a dialog panel
// over it with the item's cover, the red circled `!`, one sentence and one action.

export const frame = {
  id: '06-unsupported',
  documentTitle: '12.0 · 6 Cannot play',
  caption: {
    pill: 'SPEC',
    num: 'v0.1 · 12.0 · 6',
    screenName: 'Cannot play',
    note: 'Cover + message, launcher stays behind — never black. Focus on Back (the remote\'s Back key does the same). v0.1 does not transcode.',
  },
  layers: [
    {
      kind: 'launcher',
      dimmed: true, // the whole launcher, wallpaper included; the value is a shared-layer design token
      topBar: {
        brand: { wordmark: 'Station', logo: '/design-system/assets/logo_avatar.png' },
        entries: [
          { id: 'search', label: 'Search', icon: 'search' },
          { id: 'settings', label: 'Settings', icon: 'settings' },
        ],
        status: { state: 'online', label: 'Online' },
        clock: '21:15',
      },
      rows: [
        {
          id: 'continue',
          title: 'Continue watching',
          meta: 4,
          cards: [
            { id: 'dune', title: 'Dune: Part Two', artwork: '/artwork/dune-part-two.jpg', progress: 32 },
            { id: 'last-of-us', title: 'The Last of Us', artwork: '/artwork/the-last-of-us.jpg', progress: 68 },
            { id: 'batman', title: 'The Batman', artwork: '/artwork/the-batman.jpg', progress: 61 },
            { id: 'interstellar', title: 'Interstellar', artwork: '/artwork/interstellar.jpg', progress: 74 },
          ],
        },
        {
          id: 'recent',
          title: 'Recently played',
          meta: 3,
          cards: [
            { id: 'harbor-run', title: 'Harbor Run', artwork: '/artwork/hdmi-gaming.jpg' },
            { id: 'batman', title: 'The Batman', artwork: '/artwork/the-batman.jpg' },
            { id: 'night-signal', title: 'Night Signal', artwork: '/wallpapers/city.jpg' },
          ],
        },
      ],
      focus: null, // nothing in the launcher is focused while the dialog is up
    },
    {
      kind: 'dialog',
      cover: { artwork: '/artwork/interstellar.jpg', itemId: 'interstellar' },
      icon: 'error', // the red circled `!`; the shared layer owns the glyph
      title: 'Can\u2019t play this file',
      body: 'Interstellar uses a format this box can\u2019t play.',
      action: { id: 'back', label: 'Back', variant: 'primary', focused: true, flag: 'Focus' },
    },
  ],
};

export default frame;
