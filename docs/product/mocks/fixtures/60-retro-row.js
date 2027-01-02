/* v0.2 · 60 — Retro row.
   Data only, transcribed from docs/product/mocks/60-retro-row.html (reference PNG:
   60-retro-row.png). Home page with the Continue watching row above and HomeRow.kind =
   RETRO below. Asset paths follow the src/data/launcher.js idiom (app-root relative). */

export default {
  id: '60-retro-row',

  caption: {
    pill: 'SPEC',
    num: 'v0.2 · 60',
    screen: 'Retro row',
    sentence:
      'HomeRow.kind = RETRO: games, not emulators. A game with no core or no BIOS takes the small half-strength bracket and the hub\'s reason badge.',
  },

  topBar: {
    brand: { wordmark: 'Station', logo: 'design-system/assets/logo_avatar.png' },
    entries: [
      { id: 'search', label: 'Search', icon: 'search' },
      { id: 'settings', label: 'Settings', icon: 'settings' },
    ],
    network: { state: 'online', label: 'Online' },
    clock: '21:15',
  },

  // Focus sits on the third retro card: a game the hub cannot start (weak bracket).
  focused: 'retro-night-racer',

  rows: [
    {
      id: 'continue-watching',
      kind: 'media',
      title: 'Continue watching',
      meta: 5, // hub metaCount; the row shows four cards
      items: [
        { id: 'continue-dune', kind: 'media', name: 'Dune: Part Two', image: '/artwork/dune-part-two.jpg', progress: 32 },
        { id: 'continue-last-of-us', kind: 'media', name: 'The Last of Us', image: '/artwork/the-last-of-us.jpg', progress: 68 },
        { id: 'continue-batman', kind: 'media', name: 'The Batman', image: '/artwork/the-batman.jpg', progress: 61 },
        { id: 'continue-still-water', kind: 'media', name: 'Still Water', image: '/wallpapers/lake.jpg', progress: 15 },
      ],
    },
    {
      id: 'retro',
      kind: 'retro',
      title: 'Retro',
      meta: 4,
      // Review note in the row heading, not UI text.
      specTag: 'Games, not emulators · reason said at cataloguing',
      items: [
        // A game that runs: ordinary card.
        { id: 'retro-harbour-run-94', kind: 'game', name: 'Harbour Run ’94', image: '/artwork/hdmi-sports.jpg' },
        // runnable.reasonCode = missing-core; the short word on the badge is mock copy.
        {
          id: 'retro-castle-maze',
          kind: 'game',
          name: 'Castle Maze',
          image: '/wallpapers/lake.jpg',
          reason: 'missing-core',
          badge: 'Missing core',
        },
        // Focused: reachable but cannot start. OK says why (frame 61).
        {
          id: 'retro-night-racer',
          kind: 'game',
          name: 'Night Racer',
          image: '/wallpapers/city.jpg',
          reason: 'missing-bios',
          badge: 'Missing BIOS',
          focusFlag: 'Focus · OK says why',
        },
        { id: 'retro-pixel-kingdoms', kind: 'game', name: 'Pixel Kingdoms', image: '/artwork/hdmi-gaming.jpg' },
      ],
    },
  ],

  dialog: null,
  live: null,
};
