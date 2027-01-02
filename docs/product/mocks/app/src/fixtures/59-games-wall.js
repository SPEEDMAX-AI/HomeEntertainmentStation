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
// The capsule art is a pre-cut 2:3 stand-in: the twelve crops under
// assets/crops ('crops/2x3-*.jpg'), which assets/crops/make-crops.py cuts from
// the landscape stills and 6x2 wallpaper sheets this repo already ships. The
// aspect lives in the art data, so no tile needs the `zoom` / `objectPosition`
// crop 20-poster-wall still spells out (a landscape sheet forced into a 2:3
// box); nor is any design used twice in a row of six.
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
            art: 'crops/2x3-lake.jpg',
            artVariant: 'poster',
            tile: true,
            title: 'Harbor Run',
            state: 'Installed',
            stateAt: 'right',
            focus: { id: 'games/harbor-run', flag: 'Focus' },
          },
          {
            art: 'crops/2x3-original-4.jpg',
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
            art: 'crops/2x3-original-6.jpg',
            artVariant: 'poster',
            tile: true,
            title: 'Iron Meridian',
            state: 'Installed',
            stateAt: 'right',
          },
          {
            art: 'crops/2x3-mixed-6.jpg',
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
            art: 'crops/2x3-city.jpg',
            artVariant: 'poster',
            tile: true,
            title: 'Tidebreaker',
            state: 'Installed',
            stateAt: 'right',
          },
          {
            art: 'crops/2x3-hdmi-gaming.jpg',
            artVariant: 'poster',
            tile: true,
            title: 'Nine Lanterns',
            state: 'Not installed',
            stateAt: 'right',
            inert: true,
            brackets: true,
            weak: true,
          },
          {
            art: 'crops/2x3-original-1.jpg',
            artVariant: 'poster',
            tile: true,
            title: 'Overwinter',
            state: 'Installed',
            stateAt: 'right',
          },
          {
            art: 'crops/2x3-original-2.jpg',
            artVariant: 'poster',
            tile: true,
            title: 'Cold Open',
            state: 'Installed',
            stateAt: 'right',
          },
          {
            art: 'crops/2x3-hdmi-sports.jpg',
            artVariant: 'poster',
            tile: true,
            title: 'Final Whistle',
            state: 'Installed',
            stateAt: 'right',
          },
          {
            art: 'crops/2x3-mixed-5.jpg',
            artVariant: 'poster',
            tile: true,
            title: 'Signal Lost',
            state: 'Installed',
            stateAt: 'right',
          },
          {
            art: 'crops/2x3-original-3.jpg',
            artVariant: 'poster',
            tile: true,
            title: 'Slow Orbit',
            state: 'Not installed',
            stateAt: 'right',
            inert: true,
            brackets: true,
            weak: true,
          },
          {
            art: 'crops/2x3-original-5.jpg',
            artVariant: 'poster',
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
