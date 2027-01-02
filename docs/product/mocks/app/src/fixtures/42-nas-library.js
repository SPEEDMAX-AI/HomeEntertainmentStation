// Frame fixture - data only. No markup, no classes, no sizes.
//
// 42-nas-library: a NAS folder is another content source. One row per connected
// folder, the same poster cards as the local library - not a file manager. The
// page is the source's own name, one review tag beside it and one summary line
// under it; each row's source path is a review tag, never a row title.
//
// `view: 'rows'` with `screen.page` (the h1, its spec tag and the summary line
// under it) and `screen.hint`, per API.md A3 and the landed `rows` view.
export default {
  id: '42-nas-library',
  documentTitle: '12.0 · 18 NAS library',
  view: 'rows',
  sheets: ['smart-home'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 42',
    name: 'NAS library',
    note: 'v0.2 — a NAS directory is another content source: one row per connected folder, same cards as the local library. Assumption: page.',
  },
  screen: {
    topBar: {
      wordmark: 'Station',
      search: {},
      settings: {},
      net: { online: true },
      clock: '21:15',
    },
    page: {
      title: 'nas-01',
      specTag: 'Source, not a file browser',
      summary: {
        text: 'SMB share · 2 folders connected · the files stay on the share',
        variant: 'sh-src',
      },
    },
    rows: [
      {
        title: 'Movies',
        meta: 128,
        specTag: 'nas-01 › media › movies',
        cards: [
          { art: 'artwork/dune-part-two.jpg', title: 'Dune: Part Two', focus: { id: 'nas-01-media-movies/dune-part-two', flag: 'Focus' } },
          { art: 'artwork/the-last-of-us.jpg', title: 'The Last of Us' },
          { art: 'artwork/the-batman.jpg', title: 'The Batman' },
          { art: 'artwork/interstellar.jpg', title: 'Interstellar' },
          { art: 'wallpapers/city.jpg', title: 'Night Signal' },
        ],
      },
      {
        title: 'Family',
        meta: 42,
        specTag: 'nas-01 › media › family',
        cards: [
          { art: 'wallpapers/lake.jpg', title: 'Still Water' },
          { art: 'artwork/hdmi-gaming.jpg', title: 'Harbor Run' },
          { art: 'artwork/hdmi-sports.jpg', title: 'Match Day' },
        ],
      },
    ],
    hint: {
      text: 'Another folder on this share is added in Settings › Content sources — the same folder picker as for a local folder.',
      variant: 'sh-hint',
    },
  },
};
