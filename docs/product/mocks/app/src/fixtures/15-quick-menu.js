// Frame fixture - data only. No markup, no class names, no colour, no font size, no radius.
//
// 15-quick-menu (v0.1 · 12.0 · 15): Menu / Start opens this panel over the
// dimmed launcher - never a new screen. Four rows only: Settings, Sleep,
// Restart, Power off.
//
// Frozen API (API.md §3, §8/A2, A3, A4): the `quickMenu` view - `screen.behind`
// (the launcher layer, dimmed as a whole, nothing focusable in it) +
// `screen.quickMenu { kind: 'list' | 'confirm', heading, rows }`.
export default {
  id: '15-quick-menu',
  documentTitle: 'Quick menu',
  view: 'quickMenu',
  caption: {
    tag: 'SPEC',
    num: 'v0.1 · 12.0 · 15',
    name: 'Quick menu',
    note: 'Menu / Start opens this over the dimmed launcher — never a new screen. Four rows only: Settings, Sleep, Restart, Power off; the last two ask again. No app list.',
  },
  screen: {
    behind: {
      dimmed: true,
      topBar: {
        wordmark: 'Station',
        brandDivider: false,
        tabs: [],
        search: {},
        settings: {},
        net: { online: true },
        clock: '21:15',
      },
      rows: [
        {
          title: 'Continue watching',
          meta: 5,
          cards: [
            { art: 'artwork/dune-part-two.jpg', title: 'Dune: Part Two', progress: 32 },
            { art: 'artwork/the-last-of-us.jpg', title: 'The Last of Us', progress: 68 },
            { art: 'artwork/the-batman.jpg', title: 'The Batman', progress: 61 },
            { art: 'artwork/interstellar.jpg', title: 'Interstellar', progress: 74 },
          ],
        },
        {
          title: 'Recently played',
          meta: 4,
          cards: [
            { art: 'artwork/hdmi-gaming.jpg', title: 'Harbor Run' },
            { art: 'artwork/the-batman.jpg', title: 'The Batman' },
            { art: 'wallpapers/city.jpg', title: 'Night Signal' },
          ],
        },
      ],
    },
    quickMenu: {
      kind: 'list',
      heading: 'Quick menu',
      rows: [
        { label: 'Settings', focus: { id: 'quick-menu/settings', flag: 'Focus' } },
        { label: 'Sleep' },
        { label: 'Restart' },
        { label: 'Power off' },
      ],
    },
  },
};
