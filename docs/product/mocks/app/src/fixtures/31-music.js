// Frame fixture - data only. No markup, no classes, no sizes.
//
// 31-music: two rows - albums (square sleeves, count 9, 5 drawn) then artists
// (a shorter art box, count 6, 5 drawn). Focus sits on the first album.
//
// view 'music' (API.md A3) is src/views/MusicView.jsx. Both rows are RowHead's
// props with a MusicCard per entry; artVariant 'artist' is the shorter box,
// sheetTile is the column 0-5 of the wallpaper sheet the frame crops as
// stand-in cover art (the `--cy` crop stays on ThumbTile). `sub` is the words
// the frame shows: '<year> · <n> tracks · <n> min' for an album, '<n> albums' /
// '1 album' for an artist. Focus is `{ id, flag }` on the first album card.
export default {
  id: '31-music',
  documentTitle: 'Music',
  view: 'music',
  sheets: ['media-playback'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 31',
    name: 'Music',
    note: 'v0.2 — two rows: albums, then artists. OK on an album opens its track list (34); OK on a track plays it and lands on 32.',
  },
  screen: {
    variant: 'music',
    topBar: {
      wordmark: 'Station',
      search: {},
      settings: {},
      net: { online: true },
      clock: '21:15',
    },
    rows: [
      {
        title: 'Albums',
        meta: 9,
        specTag: 'Year · tracks · running time',
        cards: [
          { id: 'album-low-horizon', art: 'wallpapers/original-5.jpg', sheetTile: 0, title: 'Low Horizon', sub: '2021 · 9 tracks · 37 min', focus: { id: 'albums/album-low-horizon', flag: 'Focus' } },
          { id: 'album-tape-hiss', art: 'wallpapers/original-1.jpg', sheetTile: 0, title: 'Tape Hiss', sub: '2019 · 11 tracks · 48 min' },
          { id: 'album-night-ferry', art: 'wallpapers/original-6.jpg', sheetTile: 0, title: 'Night Ferry', sub: '2022 · 8 tracks · 36 min' },
          { id: 'album-paper-lanterns', art: 'wallpapers/original-3.jpg', sheetTile: 0, title: 'Paper Lanterns', sub: '2017 · 10 tracks · 44 min' },
          { id: 'album-the-long-room', art: 'wallpapers/original-4.jpg', sheetTile: 0, title: 'The Long Room', sub: '2020 · 12 tracks · 52 min' },
        ],
      },
      {
        title: 'Artists',
        meta: 6,
        cards: [
          { id: 'artist-ilsa-vane', art: 'wallpapers/mixed-2.jpg', sheetTile: 3, artVariant: 'artist', tile: true, title: 'Ilsa Vane', sub: '3 albums' },
          { id: 'artist-marlow-field', art: 'wallpapers/mixed-4.jpg', sheetTile: 1, artVariant: 'artist', tile: true, title: 'Marlow Field', sub: '2 albums' },
          { id: 'artist-north-pine', art: 'wallpapers/mixed-3.jpg', sheetTile: 2, artVariant: 'artist', tile: true, title: 'North & Pine', sub: '4 albums' },
          { id: 'artist-ola-rem', art: 'wallpapers/original-2.jpg', sheetTile: 0, artVariant: 'artist', tile: true, title: 'Ola Rem', sub: '1 album' },
          { id: 'artist-the-quiet-hours', art: 'wallpapers/mixed-6.jpg', sheetTile: 2, artVariant: 'artist', tile: true, title: 'The Quiet Hours', sub: '2 albums' },
        ],
      },
    ],
  },
};
