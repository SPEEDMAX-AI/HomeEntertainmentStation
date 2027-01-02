// Frame 15 — Quick menu — confirm (docs/product/mocks/15-quick-menu-confirm.html).
// Phase A: data only. No markup, no class names, no components — the port decides those.
// Field names follow the fixture idiom of apps/web-launcher-mock/src/data/launcher.js;
// the exact format is republished by the design line at the API freeze.

// The review annotation strip along the bottom edge: <b>SPEC</b> / .num / .screen-name / <em>.
export const caption = {
  spec: 'SPEC',
  num: 'v0.1 · 12.0 · 15',
  screenName: 'Quick menu — confirm',
  note: 'Restart and Power off ask a second time before they run. Cancel (or the Back key) returns to the four-row list. Sleep has no confirm.',
};

// The quick menu is an overlay, so the home screen stays drawn underneath — dimmed as a whole
// (wallpaper included, brightness 0.42). Nothing behind the panel is focusable.
export const dimmed = 0.42;

// Top bar. No plugin tab in this frame; Search and Settings are the two named entries.
export const topBar = {
  brand: { name: 'Station', logo: '../../../apps/web-launcher-mock/design-system/assets/logo_avatar.png' },
  tabs: [],
  entries: [
    { id: 'search', icon: 'search', label: 'Search', active: false },
    { id: 'settings', icon: 'settings', label: 'Settings', active: false },
  ],
  net: { state: 'online', label: 'Online' },
  // Rendered as 21 + dot-matrix colon + 15 (the .dcolon pair of dots).
  clock: '21:15',
};

// Home rows behind the overlay. `meta` is the hub's own count and is NOT the number of cards
// drawn: 5 continued items, 4 drawn; 4 recently played, 3 drawn.
// `art` is the frame's verbatim image reference (paths in the .html are relative to
// docs/product/mocks/); `progress` is the accent bar on the art as a percentage, absent
// when the card carries no bar.
export const rows = [
  {
    id: 'continue-watching',
    title: 'Continue watching',
    meta: 5,
    cards: [
      { id: 'dune-part-two', title: 'Dune: Part Two', art: '../../../apps/web-launcher-mock/public/artwork/dune-part-two.jpg', progress: 32 },
      { id: 'the-last-of-us', title: 'The Last of Us', art: '../../../apps/web-launcher-mock/public/artwork/the-last-of-us.jpg', progress: 68 },
      { id: 'the-batman', title: 'The Batman', art: '../../../apps/web-launcher-mock/public/artwork/the-batman.jpg', progress: 61 },
      { id: 'interstellar', title: 'Interstellar', art: '../../../apps/web-launcher-mock/public/artwork/interstellar.jpg', progress: 74 },
    ],
  },
  {
    id: 'recently-played',
    title: 'Recently played',
    meta: 4,
    cards: [
      { id: 'harbor-run', title: 'Harbor Run', art: '../../../apps/web-launcher-mock/public/artwork/hdmi-gaming.jpg' },
      { id: 'the-batman', title: 'The Batman', art: '../../../apps/web-launcher-mock/public/artwork/the-batman.jpg' },
      { id: 'night-signal', title: 'Night Signal', art: '../../../apps/web-launcher-mock/public/wallpapers/city.jpg' },
    ],
  },
];

// The Menu key opened the quick menu on Restart, which asks a second time: the panel title is
// the question and the four-row list is replaced by two choices. Sleep never reaches here.
export const overlay = {
  kind: 'quick-menu-confirm',
  title: 'Restart?',
  choices: [
    { id: 'cancel', label: 'Cancel' },
    { id: 'restart-now', label: 'Restart now' },
  ],
};

// One focus per screen; `id` names the focused element, `flag` is the annotation pill beside it.
export const focus = { id: 'cancel', flag: 'Focus' };
