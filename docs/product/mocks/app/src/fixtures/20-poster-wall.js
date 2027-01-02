// Frame fixture - data only. No markup, no class names, no colour, no font size,
// no radius.
//
// 20-poster-wall (v0.2 · 20): the immersive view of the home All row - one row,
// its head, and twelve 2:3 posters in a 6-column wall. Not a tab, not v0.1.
//
// Frozen API (API.md): the `rows` view with `container: 'wall'`; the tiles are
// `Poster`s (2:3, `badge` right, `zoom` / `objectPosition` crop); the head is
// `RowHead` (`title`, `meta`, `specTag`); focus is data on the tile that draws
// it (`focus: { id, flag }`, A1).
//
// `posters` is the one row-body key API.md does not name - it names the Poster
// component and the `wall` container; see DEMAND-batch-i.md re-raise 1.
//
// Badge rule (NOTES-media.md §12): a tile carries a badge only when the item has
// 2+ versions, and the badge is the highest version's resolution.
// `zoom` / `objectPosition` are the placeholder crop of the 2x2 wallpaper sheets
// (one tile shown instead of four) - artwork data, not a visual rule.
export default {
  id: '20-poster-wall',
  documentTitle: 'v0.2 · 12.0 · 12 Poster wall',
  view: 'rows',
  sheets: ['media'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 20',
    name: 'Poster wall',
    note: 'v0.2 — immersion view of the home ALL row, not a tab. Badge = the version that will play, only when 2+ versions exist; 6 × 2 of 7 is density.',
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
        title: 'All',
        meta: 42,
        specTag: 'Poster wall · 6 across · 7 rows · 12 drawn',
        container: 'wall',
        posters: [
          { src: 'artwork/dune-part-two.jpg', title: 'Dune: Part Two', badge: '2160p' },
          { src: 'artwork/the-last-of-us.jpg', title: 'The Last of Us' },
          { src: 'artwork/interstellar.jpg', title: 'Interstellar' },
          { src: 'artwork/the-batman.jpg', title: 'The Batman', badge: '1080p' },
          {
            src: 'wallpapers/original-5.jpg',
            title: 'Borrowed Light',
            zoom: true,
            objectPosition: 'left',
          },
          {
            src: 'wallpapers/original-3.jpg',
            title: 'Ashfall',
            zoom: true,
            objectPosition: 'left',
          },
          { src: 'artwork/hdmi-sports.jpg', title: 'Final Whistle', badge: '2160p' },
          { src: 'wallpapers/city.jpg', title: 'Night Signal' },
          {
            src: 'wallpapers/lake.jpg',
            title: 'Still Water',
            focus: { id: 'all/still-water', flag: 'Focus' },
          },
          {
            src: 'wallpapers/original-2.jpg',
            title: 'Low Tide',
            zoom: true,
            objectPosition: 'right',
          },
          {
            src: 'wallpapers/mixed-2.jpg',
            title: 'Second Sun',
            zoom: true,
            objectPosition: 'left',
          },
          {
            src: 'wallpapers/original-6.jpg',
            title: 'Quiet Hours',
            zoom: true,
            objectPosition: 'right center',
          },
        ],
      },
    ],
  },
};
