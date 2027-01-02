// Frame fixture - data only. No markup, no class names, no colour, no font size, no radius.
//
// 15-quick-menu-confirm (v0.1 · 12.0 · 15): Restart and Power off ask a second
// time before they run. Cancel (or the Back key) returns to the four-row list.
// Sleep has no confirm.
//
// Same `quickMenu` view and the same behind layer as 15-quick-menu; the panel
// switches to `kind: 'confirm'` with its own heading and two rows.
export default {
  id: '15-quick-menu-confirm',
  documentTitle: 'Quick menu — confirm',
  view: 'quickMenu',
  caption: {
    tag: 'SPEC',
    num: 'v0.1 · 12.0 · 15',
    name: 'Quick menu — confirm',
    note: 'Restart and Power off ask a second time before they run. Cancel (or the Back key) returns to the four-row list. Sleep has no confirm.',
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
      kind: 'confirm',
      heading: 'Restart?',
      rows: [
        { label: 'Cancel', focus: { id: 'quick-menu/cancel', flag: 'Focus' } },
        { label: 'Restart now' },
      ],
    },
  },
};
