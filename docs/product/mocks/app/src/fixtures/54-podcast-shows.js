// Frame fixture - data only. No markup, no classes, no colour, no font size, no
// radius.
//
// 54-podcast-shows (v0.2 · 54): the home screen's Podcasts row. A show is a card
// with 1:1 art, its author and its episode count on the second line, and - for a
// show you are part-way through - the thin bar on the art. The row ends in its
// viewAll card, which opens the show-list page: every subscribed show, the same
// four fields, as one page.
//
// view 'podcast-shows' is src/views/podcast-shows.jsx. `rows` are the rows home
// already has (the shared Row / Card, as on 01) - 54 keeps Continue watching
// above the podcast row so the frame is the home screen and not a page; `shows`
// is this frame's own row: RowHead props plus a ShowCard per entry
// (components/podcast/ShowCard.jsx).
//
// A show has no cover art in this repo, so its cover is a 1:1 stand-in crop:
// 'crops/1x1-*.jpg', cut by assets/crops/make-crops.py from a 6x2 wallpaper
// sheet the repo already ships. The crop carries the square the slot asks for,
// so the card draws it like any other picture - no tile offset, no
// `objectPosition`. `progress` is the hub's 0-100 for how far through the show
// you are - played progress, not an episode count; `sub` carries the author and
// the count. Focus is `{ id, flag }` on the first show (API.md §8 A1).
//
// sheets: `live` for the viewAll box that 50 ends its rows with (`.va-art` /
// `.va-ico` live there today), `media-playback` for the row head's review pill
// (`.row-head` / `.spec-tag`) - the sheet the media pages link.
export default {
  id: '54-podcast-shows',
  documentTitle: 'v0.2 · 54 Podcasts',
  view: 'podcast-shows',
  sheets: ['live', 'media-playback'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 54',
    name: 'Podcasts',
    note: 'v0.2 — a Podcasts row on home: 1:1 show art, author, episode count, played progress. It ends in All 12, which opens the show-list page. Assumption: one library.',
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
        // the hub's count: five, though the frame draws four cards
        meta: 5,
        cards: [
          { art: 'artwork/dune-part-two.jpg', title: 'Dune: Part Two', progress: 32 },
          { art: 'artwork/the-last-of-us.jpg', title: 'The Last of Us', progress: 68 },
          { art: 'artwork/the-batman.jpg', title: 'The Batman', progress: 61 },
          { art: 'artwork/interstellar.jpg', title: 'Interstellar', progress: 74 },
        ],
      },
    ],
    shows: {
      title: 'Podcasts',
      meta: 12,
      specTag: '1:1 show art · author · episodes · played progress',
      cards: [
        {
          id: 'show-the-slow-signal',
          art: 'crops/1x1-original-2.jpg',
          title: 'The Slow Signal',
          sub: 'Nadia Okonjo · 128 episodes',
          progress: 38,
          focus: { id: 'podcasts/the-slow-signal', flag: 'Focus' },
        },
        {
          id: 'show-harbour-notes',
          art: 'crops/1x1-original-4.jpg',
          title: 'Harbour Notes',
          sub: 'Tomas Berger · 64 episodes',
          progress: 12,
        },
        {
          id: 'show-field-recordings',
          art: 'crops/1x1-original-6.jpg',
          title: 'Field Recordings',
          sub: 'Ilse Marchetti · 41 episodes',
        },
        {
          id: 'show-the-understory',
          art: 'crops/1x1-original-3.jpg',
          title: 'The Understory',
          sub: 'Priya Raman · 96 episodes',
          progress: 71,
        },
        // the row's viewAll card: OK opens the show-list page
        { variant: 'va', title: 'All 12' },
      ],
    },
  },
};
