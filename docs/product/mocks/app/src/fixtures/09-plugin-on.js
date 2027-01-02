// Frame fixture - data only. No markup, no class names, no colour, no font size, no radius.
//
// 09-plugin-on (v0.1 · 12.0 · 9): Home with the sample plugin on - one plugin
// tab in the top bar, one widget strip (its own row head, shorter than a content
// row), then the same three rows as 10-plugin-off, on a dense screen.
//
// Frozen API (API.md §4, §8/A3, A4): `rows` view + `screen.widgets` (an array,
// one per plugin); TopBar `brandDivider` and `tabs[].specTag`; focus as shipped
// in Card.jsx / 01-home.js: `focus: { id, flag }` on the card that carries it
// (API.md §8/A1 as text still says `focus: true` + `flag` - see
// DEMAND-batch-d.md, "A1 drift").
export default {
  id: '09-plugin-on',
  documentTitle: '12.0 · 9 Plugin on',
  view: 'rows',
  caption: {
    tag: 'SPEC',
    num: 'v0.1 · 12.0 · 9',
    name: 'Plugin on',
    note: 'One plugin = one tab + one widget shorter than a row, with its own dot-matrix row title. The tab is D-pad reachable; focus starts on the first content card.',
  },
  screen: {
    variant: 'dense',
    topBar: {
      wordmark: 'Station',
      brandDivider: true,
      // one enabled plugin = one tab; the pill is the frame's spec-tag
      tabs: [{ label: 'Reminders', specTag: 'Plugin tab' }],
      search: {},
      settings: {},
      net: { online: true },
      clock: '21:15',
    },
    // one widget per plugin (WIRE §8: key = widget:<pluginId>, title = widget.title),
    // drawn between the top bar and the rows, not focusable
    widgets: [
      {
        title: 'Reminders',
        body: 'Friday · Movie night at 8:00',
        specTag: 'Widget · shorter than a row',
      },
    ],
    rows: [
      {
        title: 'Continue watching',
        meta: 5,
        cards: [
          { art: 'artwork/dune-part-two.jpg', title: 'Dune: Part Two', progress: 32 },
          { art: 'artwork/the-last-of-us.jpg', title: 'The Last of Us', progress: 68, focus: { id: 'continue-watching/the-last-of-us', flag: 'Focus' } },
          { art: 'artwork/the-batman.jpg', title: 'The Batman', progress: 61 },
          { art: 'artwork/interstellar.jpg', title: 'Interstellar', progress: 74 },
          { art: 'wallpapers/city.jpg', title: 'Night Signal', progress: 15 },
        ],
      },
      {
        title: 'Recently played',
        meta: 4,
        cards: [
          { art: 'artwork/hdmi-gaming.jpg', title: 'Harbor Run' },
          { art: 'artwork/the-batman.jpg', title: 'The Batman' },
          { art: 'wallpapers/city.jpg', title: 'Night Signal' },
          { art: 'wallpapers/lake.jpg', title: 'Still Water' },
        ],
      },
      {
        title: 'All',
        meta: 12,
        cards: [
          { art: 'artwork/interstellar.jpg', title: 'Interstellar' },
          { art: 'artwork/dune-part-two.jpg', title: 'Dune: Part Two' },
          { art: 'artwork/the-last-of-us.jpg', title: 'The Last of Us' },
          { art: 'artwork/the-batman.jpg', title: 'The Batman' },
        ],
      },
    ],
  },
};
