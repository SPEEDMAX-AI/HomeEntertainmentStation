// Frame fixture - data only. No markup, no classes, no sizes, no colour, no
// font size, no radius.
//
// 12.0 · 15 Quick menu: Menu / Start opens this over the dimmed launcher - never
// a new screen. Four rows only: Settings, Sleep, Restart, Power off; the last two
// ask again. No app list.
//
// API.md §3: `view: 'quickMenu'` - launcher layer dimmed + the 460 px right-rail
// panel, `kind: 'list'` here (the second ask is `kind: 'confirm'`, another
// frame). §2: the dimmed launcher carries `dimmed` so the panel's backdrop-filter
// samples dimmed pixels, and it draws no ring, no weak mark and no flag - so no
// card here has `focus`; the one focus is the Settings row inside the panel, and
// the pill's place (+18 to the right) is the panel component's business.
// `confirm` is the behaviour this still carries and does not draw.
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
    launcher: {
      dimmed: 0.42,
      topBar: {
        wordmark: 'Station',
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
        { label: 'Settings', flag: 'Focus', focus: true },
        { label: 'Sleep' },
        { label: 'Restart', confirm: true },
        { label: 'Power off', confirm: true },
      ],
    },
  },
};
