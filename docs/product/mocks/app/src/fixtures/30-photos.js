// Frame fixture - data only. No markup, no classes, no sizes.
//
// 30-photos: an album heading over a 3-column photo grid, each photo keeping
// its own aspect ratio. No text on a tile; the focused one carries the brackets
// and the Focus pill.
//
// view 'photos' (API.md A3) is src/views/PhotosView.jsx. row is RowHead's props;
// items are the photo tiles: aspect ('4:3' | '16:9' | '3:2' - the photo's own
// ratio, the frame's class per photo), art (asset tail, see assets.js) and
// sheetTile, the column 0-5 of the 6x2 wallpaper sheet the frame crops as a
// stand-in photo. A photo with no sheetTile is a real photograph that just
// covers its box (city.jpg, lake.jpg). The per-box `--cy` offsets stay on
// ThumbTile, never here. Focus is `{ id, flag }` on the focused photo (API.md
// A1).
export default {
  id: '30-photos',
  documentTitle: 'v0.2 · 12.0 · 12 Photos',
  view: 'photos',
  sheets: ['media-playback'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 30',
    name: 'Photos',
    note: 'v0.2 — OK opens the photo, it does not play it. 42 photos in 3 columns, each its own aspect. Assumption: one directory = one album.',
  },
  screen: {
    variant: 'photos',
    topBar: {
      wordmark: 'Station',
      search: {},
      settings: {},
      net: { online: true },
      clock: '21:15',
    },
    kicker: 'Photos',
    row: {
      title: 'Summer 2024',
      meta: 42,
      specTag: 'Scroll · more below',
      items: [
        { id: 'photo-1', aspect: '4:3', art: 'wallpapers/city.jpg' },
        { id: 'photo-2', aspect: '16:9', art: 'wallpapers/mixed-4.jpg', sheetTile: 3, focus: { id: 'summer-2024/photo-2', flag: 'Focus' } },
        { id: 'photo-3', aspect: '3:2', art: 'wallpapers/mixed-4.jpg', sheetTile: 1 },
        { id: 'photo-4', aspect: '3:2', art: 'wallpapers/lake.jpg' },
        { id: 'photo-5', aspect: '16:9', art: 'wallpapers/mixed-5.jpg', sheetTile: 3 },
        { id: 'photo-6', aspect: '4:3', art: 'wallpapers/mixed-3.jpg', sheetTile: 0 },
      ],
    },
  },
};
