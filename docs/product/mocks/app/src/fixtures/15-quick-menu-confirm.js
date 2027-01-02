// Frame fixture - data only. No markup, no classes, no sizes.
//
// 15-quick-menu-confirm (v0.1 · 12.0 · 15). The Menu key opened the quick menu on
// Restart, which asks a second time: the panel title is the question and the
// four-row list is replaced by two choices. Sleep never reaches here.
//
// Shaped like 01-home.js. Two things this frame needs that the stage-0 shape has
// no home for yet - `screen.overlay` and a view that draws the launcher behind it
// in mock.css `.behind` - are in DEMAND-c.md (G4, G5). The dim is mock.css
// `.behind`, so no value for it lives here.
//
// Behind the panel the home rows stay drawn, dimmed as a whole (wallpaper too).
// Nothing behind the panel is focusable. `meta` is the hub's own count, not the
// number of cards drawn: 5 continued items with 4 drawn, 4 recently played with
// 3 drawn.
export default {
  id: '15-quick-menu-confirm',
  documentTitle: 'Quick menu — confirm',
  view: 'rows-overlay', // provisional name - see DEMAND-c.md
  caption: {
    tag: 'SPEC',
    num: 'v0.1 · 12.0 · 15',
    name: 'Quick menu — confirm',
    note: 'Restart and Power off ask a second time before they run. Cancel (or the Back key) returns to the four-row list. Sleep has no confirm.',
  },
  screen: {
    // TopBar props, as 01-home writes them. No plugin tab in this frame, so the
    // brand carries no divider.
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
    // The quick-menu panel in its confirm state: a ListItem ('qm-row') per choice,
    // focus on the first. No icon, no error ink, no dialog action button.
    overlay: {
      kind: 'quick-menu-confirm',
      heading: 'Restart?',
      rows: [
        { variant: 'qm-row', label: 'Cancel', focus: true, flag: 'Focus' },
        { variant: 'qm-row', label: 'Restart now' },
      ],
    },
  },
};
