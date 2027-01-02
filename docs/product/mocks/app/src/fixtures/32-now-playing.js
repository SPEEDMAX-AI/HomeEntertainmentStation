// Frame fixture - data only. No markup, no classes, no sizes.
//
// 32-now-playing: music's own page - hero art, the track, the progress row with
// three round controls, and the queue panel. Still a launcher page: same top
// bar, plain .screen.
//
// view 'nowPlaying' (API.md A3) is src/views/NowPlayingView.jsx. The cover is the
// same artwork as the focused album on 31 (sheetTile: column 0-5 of the
// wallpaper sheet, the `--cy` crop stays on ThumbTile). progress.value is the
// percent the frame draws (38) - it is not derived from the two timestamps,
// because 1:12 of 3:08 rounds to 38.3 %. Controls carry an id ('previous' |
// 'pause' | 'next'), a size ('lg' is the 116 px one) and `focus: { id, flag }`
// on the pause button (API.md A1: the id is element-scoped for a control).
// Queue rows are name + duration.
export default {
  id: '32-now-playing',
  documentTitle: 'v0.2 · 12.0 · 14 Now playing',
  view: 'nowPlaying',
  sheets: ['media-playback'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 32',
    name: 'Now playing',
    note: "v0.2 — music's own page; coming from an album, OK lands here. The queue is the rest of this album. No volume; a video or game stops the music.",
  },
  screen: {
    topBar: {
      wordmark: 'Station',
      search: {},
      settings: {},
      net: { online: true },
      clock: '21:15',
    },
    nowPlaying: {
      art: 'wallpapers/original-5.jpg',
      sheetTile: 0,
      kicker: 'Now playing',
      title: 'Harbour Lights',
      artistLine: 'Ilsa Vane · Low Horizon',
      progress: { elapsed: '1:12', duration: '3:08', value: 38 },
      controls: [
        { id: 'previous' },
        { id: 'pause', size: 'lg', focus: { id: 'control:pause', flag: 'Focus' } },
        { id: 'next' },
      ],
      queue: {
        kicker: 'Rest of this album',
        title: 'Up next',
        rows: [
          { id: 'salt-air', title: 'Salt Air', duration: '4:02' },
          { id: 'two-winters', title: 'Two Winters', duration: '3:41' },
          { id: 'ferry-at-dusk', title: 'Ferry at Dusk', duration: '5:12' },
          { id: 'long-way-north', title: 'Long Way North', duration: '2:58' },
        ],
      },
    },
  },
};
