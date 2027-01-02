// Frame fixture - data only. No markup, no classes, no sizes.
//
// 34-album-tracks: an album's track list
// (docs/product/mocks/NOTES-photos-music-player.md, the 12.0 · 16 candidate).
// The `album` view and the components this frame needs are requested in
// ../DEMAND-k.md.
export default {
  id: '34-album-tracks',
  documentTitle: 'Album',
  view: 'album',
  sheets: ['media-playback'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 34',
    name: 'Album',
    note: "v0.2 — the album's track list: OK on a track plays it and lands on 32. Track 1 is playing now. Assumption: albums come from the music row.",
  },
  screen: {
    // launcher screen: `.screen.music`, the standard top bar over the wallpaper
    variant: 'music',
    topBar: {
      wordmark: 'Station',
      search: {},
      settings: {},
      net: { online: true },
      clock: '21:15',
    },
    album: {
      caps: 'Album',
      title: 'Low Horizon',
      // artist · year · track count · running time (32 now playing renders the
      // same slot as "Ilsa Vane · Low Horizon")
      subtitle: 'Ilsa Vane · 2021 · 9 tracks · 37 min',
      // the sleeve is one tile of an existing 6x2 wallpaper sheet (no new art in the repo)
      cover: { art: 'wallpapers/original-5.jpg', tile: 0 },
      tracks: [
        { id: 'low-horizon', number: 1, title: 'Low Horizon', duration: '4:12', current: true, tag: 'Now playing' },
        { id: 'salt-air', number: 2, title: 'Salt Air', duration: '4:02' },
        // A1: focus is data on the element that draws it - here the track row
        { id: 'two-winters', number: 3, title: 'Two Winters', duration: '3:41', focus: true, flag: 'Focus' },
        { id: 'ferry-at-dusk', number: 4, title: 'Ferry at Dusk', duration: '5:12' },
        { id: 'long-way-north', number: 5, title: 'Long Way North', duration: '2:58' },
        { id: 'paper-moon', number: 6, title: 'Paper Moon', duration: '3:20' },
        { id: 'cold-harbour', number: 7, title: 'Cold Harbour', duration: '4:44' },
        { id: 'window-seat', number: 8, title: 'Window Seat', duration: '3:05' },
        { id: 'last-ferry', number: 9, title: 'Last Ferry', duration: '5:20' },
      ],
    },
  },
};
