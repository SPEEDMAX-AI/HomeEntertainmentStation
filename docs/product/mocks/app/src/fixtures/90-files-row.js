// Frame fixture - data only. No markup, no classes, no sizes.
//
// 90: the Files row - the same home skeleton as 80 (top bar, Continue watching,
// one more row with a review pill). A folder is an entry, not a poster: the card's
// art box holds the folder glyph (the `icon` token, no artwork) and the card
// carries the folder's own name. No hint under the rows in this frame.
export default {
  id: '90-files-row',
  documentTitle: 'v0.2 · 90 Files row',
  view: 'rows',
  sheets: ['v02'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 90',
    name: 'Files row',
    note: 'HomeRow.kind = FILES: the folders the browser can open, as cards. A folder is an entry, not a poster: folder icon and its own name.',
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
          { art: 'artwork/the-last-of-us.jpg', title: 'The Last of Us', progress: 68 },
          { art: 'artwork/the-batman.jpg', title: 'The Batman', progress: 61 },
          { art: 'artwork/interstellar.jpg', title: 'Interstellar', progress: 74 },
        ],
      },
      {
        title: 'Files',
        meta: 3,
        specTag: 'Folders, not posters · OK opens the folder',
        cards: [
          { icon: 'folder', title: 'USB drive', focus: { id: 'files/usb-drive', flag: 'Focus' } },
          { icon: 'folder', title: 'Downloads' },
          { icon: 'folder', title: 'Camera card' },
        ],
      },
    ],
  },
};
