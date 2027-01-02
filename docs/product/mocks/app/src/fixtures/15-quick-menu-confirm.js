// Frame fixture - data only. No markup, no classes, no sizes.
//
// 15-quick-menu-confirm (v0.1 · 12.0 · 15). The Menu key opened the quick menu on
// Restart, which asks a second time: the panel heading is the question and the
// four-row list is replaced by two choices. Sleep never reaches here.
//
// `view: 'quickMenu'` per API.md §3: the launcher layer dimmed, plus the 460 px
// right-rail panel with `kind: 'confirm'`. Same shape as batch b's 15-quick-menu
// (`screen.behind` + `screen.quickMenu`), which is the `kind: 'list'` state of
// the same panel. The launcher carries no focus, no weak and no flag - nothing
// behind the panel is focusable, and `dimmed` is the boolean of API.md §8 A2
// (the 0.42 lives in mock.css `.behind`; no colour, size or radius here).
//
// `meta` is the hub's own count, not the number of cards drawn: 5 continued
// items with 4 drawn, 4 recently played with 3 drawn.
export default {
  id: '15-quick-menu-confirm',
  documentTitle: 'Quick menu — confirm',
  view: 'quickMenu',
  sheets: [],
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
    // The panel in its confirm state: the question as the heading, then two
    // choices. The rows are the panel's own ListItem shape - no variant field,
    // the QuickMenu knows what it draws. Focus is data on the row that draws it,
    // `focus: { id, flag }` (API.md §8 A1).
    quickMenu: {
      kind: 'confirm',
      heading: 'Restart?',
      rows: [
        { label: 'Cancel', focus: { id: 'cancel', flag: 'Focus' } },
        { label: 'Restart now' },
      ],
    },
  },
};
