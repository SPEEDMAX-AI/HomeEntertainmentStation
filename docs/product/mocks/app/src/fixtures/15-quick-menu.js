// Frame fixture - data only. No markup, no classes, no sizes.
//
// 12.0 · 15 Quick menu: Menu / Start opens this over the dimmed launcher - never
// a new screen. Four rows only: Settings, Sleep, Restart, Power off; the last two
// ask again. No app list.
//
// `view: 'quickMenu'` and `screen.behind` are the shape this frame needs and the
// layer does not have yet (src/views/index.js has `rows` only, and none of the
// nine components draws the side panel) - see app/DEMAND-b.md. `confirm` is data
// only in this still: the second ask is 15-quick-menu-confirm, another frame.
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
