// Data-only fixture for docs/product/mocks/40-smart-home.html (SPEC v1.0 · 40).
// Plain data — no markup, no components, no styling decisions. The caption, the top bar,
// the three rows and their cards are drawn by the shared components.
// Artwork paths are the public-root paths apps/web-launcher-mock uses in
// src/data/launcher.js; how the port resolves them is a shared-layer decision.

export const caption = {
  pill: 'SPEC',
  num: 'v1.0 · 40',
  screenName: 'Smart home row',
  em: 'v1.0 — a home row, not a page: scenes first, devices, max 8 from the hub. OK runs one action in place; the status text is the readback.',
};

// The whole screen sits behind the top bar; no spec tag, no page title on this frame.
export const screen = { layout: 'default' };

export const topBar = {
  brand: 'Station',
  search: { label: 'Search' },
  settings: { label: 'Settings' },
  net: { state: 'online', label: 'Online' },
  clock: '21:15',
};

// One focus per screen: the brackets wrap the first smart-home tile.
export const focusFlag = 'Focus';

export const rows = [
  {
    id: 'continue-watching',
    kind: 'CONTENT',
    title: 'Continue watching',
    meta: 5,
    cards: [
      { id: 'dune-part-two', kind: 'poster', title: 'Dune: Part Two', art: '/artwork/dune-part-two.jpg', progress: 32 },
      { id: 'the-last-of-us', kind: 'poster', title: 'The Last of Us', art: '/artwork/the-last-of-us.jpg', progress: 68 },
      { id: 'the-batman', kind: 'poster', title: 'The Batman', art: '/artwork/the-batman.jpg', progress: 61 },
      { id: 'interstellar', kind: 'poster', title: 'Interstellar', art: '/artwork/interstellar.jpg', progress: 74 },
    ],
  },
  {
    id: 'recently-played',
    kind: 'CONTENT',
    title: 'Recently played',
    meta: 4,
    cards: [
      { id: 'harbor-run', kind: 'poster', title: 'Harbor Run', art: '/artwork/hdmi-gaming.jpg' },
      { id: 'the-batman-recent', kind: 'poster', title: 'The Batman', art: '/artwork/the-batman.jpg' },
      { id: 'night-signal', kind: 'poster', title: 'Night Signal', art: '/wallpapers/city.jpg' },
      { id: 'still-water', kind: 'poster', title: 'Still Water', art: '/wallpapers/lake.jpg' },
    ],
  },
  {
    id: 'smart-home',
    kind: 'SMART_HOME',
    title: 'Smart home',
    meta: 8,
    specTag: 'One action in place · no panel',
    // Scenes first (no status line — a scene has no persistent state), devices after.
    // `icon` names the smart-home domain; `state` selects the dimmed readback
    // (offline = the device is away, unavailable = not controllable), otherwise null.
    cards: [
      { id: 'movie-night', kind: 'scene', title: 'Movie night', icon: 'scene', focus: true },
      { id: 'lights-out', kind: 'scene', title: 'Lights out', icon: 'scene' },
      // `Home` (house icon, no status line) is drawn exactly like the two scenes, so the
      // fixture files it the same way; whether it is a scene, a room or a shortcut is a
      // product question, the frame gives it no status readback.
      { id: 'home', kind: 'scene', title: 'Home', icon: 'home' },
      { id: 'living-room-lamp', kind: 'device', title: 'Living room lamp', icon: 'light', subtitle: 'On · 50%' },
      { id: 'living-room-ac', kind: 'device', title: 'Living room AC', icon: 'thermostat', subtitle: 'Cooling 24° · 26° now' },
      { id: 'ceiling-fan', kind: 'device', title: 'Ceiling fan', icon: 'fan', subtitle: 'On · 3' },
      { id: 'bedroom-blinds', kind: 'device', title: 'Bedroom blinds', icon: 'cover', subtitle: 'Unavailable', state: 'unavailable' },
      { id: 'floor-lamp', kind: 'device', title: 'Floor lamp', icon: 'switch', subtitle: 'Offline', state: 'offline' },
    ],
  },
];
