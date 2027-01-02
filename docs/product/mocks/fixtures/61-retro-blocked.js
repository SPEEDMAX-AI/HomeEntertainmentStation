/* v0.2 · 61 — Retro, cannot start.
   Data only, transcribed from docs/product/mocks/61-retro-blocked.html (reference PNG:
   61-retro-blocked.png). The retro row dimmed behind a dialog that names the missing
   piece. Asset paths follow the src/data/launcher.js idiom (app-root relative). */

export default {
  id: '61-retro-blocked',

  caption: {
    pill: 'SPEC',
    num: 'v0.2 · 61',
    screen: 'Retro — cannot start',
    sentence:
      'Nothing starts into a black screen: the hub names the missing piece (missing-core / missing-bios) at cataloguing. Back returns.',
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

  // Focus sits on the dialog's only button, not on the card that was pressed.
  focused: 'back',

  // The retro row, dimmed as a whole (wallpaper included) behind the dialog. Same four
  // games as frame 60, but no focus and no spec tag; Pixel Kingdoms uses different art
  // here (wallpapers/mixed-2.jpg) than on 60 (artwork/hdmi-gaming.jpg) — as in the mock.
  rows: [
    {
      id: 'retro',
      kind: 'retro',
      title: 'Retro',
      meta: 4,
      items: [
        { id: 'retro-harbour-run-94', kind: 'game', name: 'Harbour Run ’94', image: '/artwork/hdmi-sports.jpg' },
        {
          id: 'retro-castle-maze',
          kind: 'game',
          name: 'Castle Maze',
          image: '/wallpapers/lake.jpg',
          reason: 'missing-core',
          badge: 'Missing core',
        },
        {
          id: 'retro-night-racer',
          kind: 'game',
          name: 'Night Racer',
          image: '/wallpapers/city.jpg',
          reason: 'missing-bios',
          badge: 'Missing BIOS',
        },
        { id: 'retro-pixel-kingdoms', kind: 'game', name: 'Pixel Kingdoms', image: '/wallpapers/mixed-2.jpg' },
      ],
    },
  ],

  dialog: {
    id: 'dialog',
    tone: 'error',
    title: 'Night Racer can’t start',
    body:
      'This console needs a BIOS file and the hub has none. It checked when the game was added, so the card already says Missing BIOS, and the game will start once the file is in place.',
    // The game's own art, not the console's: no emulator is named anywhere on the screen.
    cover: '/wallpapers/city.jpg',
    actions: [{ id: 'back', label: 'Back', role: 'primary', focusFlag: 'Focus' }],
    // No “install the core” action: V0.2-WIRE has no endpoint for it.
    dismiss: 'back',
  },

  live: null,
};
