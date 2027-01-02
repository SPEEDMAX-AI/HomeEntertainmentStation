// Fixture — frame 15-quick-menu.html (12.0 · 15 Quick menu).
// Data only: no markup, no class names, no component imports.
// Two layers: the launcher, dimmed as a whole, and the quick-menu panel anchored to the
// right edge with its own focus. Four rows only — no app list, no lock screen.

export const frame = {
  id: '15-quick-menu',
  documentTitle: 'Quick menu',
  caption: {
    pill: 'SPEC',
    num: 'v0.1 · 12.0 · 15',
    screenName: 'Quick menu',
    note: 'Menu / Start opens this over the dimmed launcher — never a new screen. Four rows only: Settings, Sleep, Restart, Power off; the last two ask again. No app list.',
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
          meta: 5,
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
          meta: 4,
          cards: [
            { id: 'harbor-run', title: 'Harbor Run', artwork: '/artwork/hdmi-gaming.jpg' },
            { id: 'batman', title: 'The Batman', artwork: '/artwork/the-batman.jpg' },
            { id: 'night-signal', title: 'Night Signal', artwork: '/wallpapers/city.jpg' },
          ],
        },
      ],
      focus: null, // the launcher's own focus is suspended while the menu is open
    },
    {
      kind: 'quickMenu',
      heading: 'Quick menu',
      rows: [
        { id: 'settings', label: 'Settings', focused: true, flag: 'Focus' },
        { id: 'sleep', label: 'Sleep' },
        { id: 'restart', label: 'Restart', confirm: true },
        { id: 'power-off', label: 'Power off', confirm: true },
      ],
    },
  ],
};

export default frame;
