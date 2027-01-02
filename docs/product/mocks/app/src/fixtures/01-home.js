// Frame fixture - data only. No markup, no classes, no sizes, no colour.
//
// This is the template for the other frames: copy its shape, change the data.
// The words are the words the frame shows; every decision about how they look
// belongs to the component that draws them and to mock.css (API.md §1).
//
//   id             the frame's file name without .html; it is the `?frame=` key
//   documentTitle  the HTML frames' <title>
//   view           which shape draws it; see src/views/index.js
//   sheets         extra stylesheets the HTML frame links, in its order
//                  (mock.css is always loaded); see src/sheets.js
//   caption        { tag, num, name, note } - the review strip; see Caption.jsx
//   screen         { variant, topBar, empty, rows } - see Screen.jsx, TopBar.jsx,
//                  EntryCard.jsx, Row.jsx
//
// A row is { title, meta, cards } and a card is Card's props (Card.jsx):
// art, title, sub, kind, progress, state, weak, inert, loading, same, inertTag.
// `meta` is the hub's own count for the row, not the number of cards drawn.
//
// Focus is data on the element that draws it: `focus: { id, flag }` (API.md §2).
// The id carries its row - continue-watching/the-last-of-us - because one item
// can sit in two rows and focus stays on its own copy; the flag is the pill text
// ('Focus', 'Focus · OK does nothing').
export default {
  id: '01-home',
  documentTitle: '12.0 · 1 Home',
  view: 'rows',
  caption: {
    tag: 'SPEC',
    num: 'v0.1 · 12.0 · 1',
    name: 'Home',
    note: "Content rows only. Settings is off the focus path (Menu / Start opens it); clock and network status are not focusable. Row meta is the hub's count.",
  },
  screen: {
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
          {
            art: 'artwork/the-last-of-us.jpg',
            title: 'The Last of Us',
            progress: 68,
            focus: { id: 'continue-watching/the-last-of-us', flag: 'Focus' },
          },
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
        meta: 42,
        cards: [
          { art: 'artwork/interstellar.jpg', title: 'Interstellar' },
          { art: 'artwork/dune-part-two.jpg', title: 'Dune: Part Two' },
          { art: 'artwork/the-last-of-us.jpg', title: 'The Last of Us' },
          { art: 'artwork/the-batman.jpg', title: 'The Batman' },
          { art: 'wallpapers/lake.jpg', title: 'Still Water' },
        ],
      },
    ],
  },
};
