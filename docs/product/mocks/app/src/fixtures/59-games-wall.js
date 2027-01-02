// Frame fixture - data only. No markup, no class names, no colour, no font size,
// no radius.
//
// 59-games-wall (v0.2 · 59): the games library as a wall - the poster wall's
// shape (20) drawn with the game card's install states (04). Six 2:3 Steam
// library capsules across, the name under each, the install state on the tile.
//
// Frozen API (API.md): the `rows` view with `container: 'wall'`; the tiles are
// `Card`s whose art is the 2:3 capsule (`artVariant`), and the state badge is
// `.state.right` so it never meets the focus pill; focus is data on the tile
// that draws it (`focus: { id, flag }`, A1); the head is `RowHead`.
//
// State rule (04; domain 07 §2.1 `runnable`): a game the hub cannot start carries
// its reason badge and the small half-strength bracket (`brackets` + `weak`) -
// 'Not installed' (nothing on disk) dims, 'Not ready' (installed but not fully:
// downloading or updating, hence the download bar) keeps light and shows the bar.
// Display only in this phase, so no tile draws the play mark.
//
// The wallpaper stand-ins are cropped the same way 20 crops the 2x2 sheets (one
// tile of the sheet, not four) - artwork data, not a visual rule.
export default {
  id: '59-games-wall',
  documentTitle: 'v0.2 · 59 Games wall',
  view: 'rows',
  sheets: ['media'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 59',
    name: 'Games wall',
    note: 'v0.2 — the Steam library as a wall: capsule, name, install state. Dim + half-strength bracket = the hub cannot start it. Display only this phase: no launch.',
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
        title: 'Games',
        meta: 42,
        specTag: 'Games wall · 6 across · 7 rows · 12 drawn',
        container: 'wall',
        cards: [
          {
            art: 'artwork/hdmi-gaming.jpg',
            artVariant: 'poster',
            tile: true,
            title: 'Harbor Run',
            state: 'Installed',
            stateAt: 'right',
            focus: { id: 'games/harbor-run', flag: 'Focus' },
          },
          {
            art: 'wallpapers/lake.jpg',
            artVariant: 'poster',
            tile: true,
            title: 'Dust Circuit',
            state: 'Not installed',
            stateAt: 'right',
            inert: true,
            brackets: true,
            weak: true,
          },
          {
            art: 'wallpapers/mixed-4.jpg',
            artVariant: 'poster zoom',
            objectPosition: '60%',
            tile: true,
            title: 'Iron Meridian',
            state: 'Installed',
            stateAt: 'right',
          },
          {
            art: 'wallpapers/city.jpg',
            artVariant: 'poster',
            tile: true,
            title: 'Pale Circuit',
            state: 'Not ready',
            stateAt: 'right',
            loading: true,
            download: true,
            brackets: true,
            weak: true,
          },
          {
            art: 'wallpapers/original-3.jpg',
            artVariant: 'poster zoom',
            objectPosition: 'left',
            tile: true,
            title: 'Tidebreaker',
            state: 'Installed',
            stateAt: 'right',
          },
          {
            art: 'wallpapers/mixed-3.jpg',
            artVariant: 'poster zoom',
            objectPosition: '40%',
            tile: true,
            title: 'Nine Lanterns',
            state: 'Not installed',
            stateAt: 'right',
            inert: true,
            brackets: true,
            weak: true,
          },
          {
            art: 'wallpapers/mixed-2.jpg',
            artVariant: 'poster zoom',
            objectPosition: 'left',
            tile: true,
            title: 'Overwinter',
            state: 'Installed',
            stateAt: 'right',
          },
          {
            art: 'wallpapers/original-2.jpg',
            artVariant: 'poster zoom',
            objectPosition: '40%',
            tile: true,
            title: 'Cold Open',
            state: 'Installed',
            stateAt: 'right',
          },
          {
            art: 'artwork/hdmi-sports.jpg',
            artVariant: 'poster',
            tile: true,
            title: 'Final Whistle',
            state: 'Installed',
            stateAt: 'right',
          },
          {
            art: 'wallpapers/original-6.jpg',
            artVariant: 'poster zoom',
            objectPosition: 'right center',
            tile: true,
            title: 'Signal Lost',
            state: 'Installed',
            stateAt: 'right',
          },
          {
            art: 'wallpapers/original-2.jpg',
            artVariant: 'poster zoom',
            objectPosition: 'right',
            tile: true,
            title: 'Slow Orbit',
            state: 'Not installed',
            stateAt: 'right',
            inert: true,
            brackets: true,
            weak: true,
          },
          {
            art: 'wallpapers/original-4.jpg',
            artVariant: 'poster zoom',
            objectPosition: 'left',
            tile: true,
            title: 'Deep Static',
            state: 'Installed',
            stateAt: 'right',
          },
        ],
      },
    ],
  },
};
