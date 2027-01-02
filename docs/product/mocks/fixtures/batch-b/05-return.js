// Fixture — frame 05-return.html (12.0 · 5 Return).
// Data only: no markup, no class names, no component imports.
// One launcher layer, three home rows; focus is on the card that was playing
// (`The Last of Us`) in the row it came from (`Continue watching`).

export const frame = {
  id: '05-return',
  documentTitle: '12.0 · 5 Return',
  caption: {
    pill: 'SPEC',
    num: 'v0.1 · 12.0 · 5',
    screenName: 'Return',
    note: 'Back from playback: focus lands on the item that was playing, in the row it came from. Never another row or copy.',
  },
  layers: [
    {
      kind: 'launcher',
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
        {
          id: 'all',
          title: 'All',
          meta: 12,
          cards: [
            { id: 'interstellar', title: 'Interstellar', artwork: '/artwork/interstellar.jpg' },
            { id: 'dune', title: 'Dune: Part Two', artwork: '/artwork/dune-part-two.jpg' },
            { id: 'last-of-us', title: 'The Last of Us', artwork: '/artwork/the-last-of-us.jpg' },
            { id: 'batman', title: 'The Batman', artwork: '/artwork/the-batman.jpg' },
          ],
        },
      ],
      focus: {
        kind: 'card',
        rowId: 'continue',
        itemId: 'last-of-us',
        ring: 'large', // brackets wrap the artwork tile, the title stays outside
        flag: 'Focus',
      },
    },
  ],
};

export default frame;
