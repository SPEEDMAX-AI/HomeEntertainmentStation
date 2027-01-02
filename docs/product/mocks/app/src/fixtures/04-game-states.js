// Frame fixture - data only. No markup, no classes, no sizes.
//
// 12.0 · 4 Game states: one row of games in the `games` card size. Only the
// installed card starts; the other two are reachable and do nothing - they dim,
// carry a short reason badge and the small half-strength bracket. This frame
// draws that bracket on both non-runnable cards although neither is focused,
// which is Card's `brackets` prop.
export default {
  id: '04-game-states',
  documentTitle: '12.0 · 4 Game states',
  view: 'rows',
  caption: {
    tag: 'SPEC',
    num: 'v0.1 · 12.0 · 4',
    name: 'Game states',
    note: 'Only the installed card starts; OK does nothing on the other two. Non-runnable cards dim, get a short badge and the smaller half-strength bracket.',
  },
  screen: {
    variant: 'games',
    topBar: {
      wordmark: 'Station',
      search: {},
      settings: {},
      net: { online: true },
      clock: '21:15',
    },
    rows: [
      {
        title: 'Recently played',
        meta: 3,
        cards: [
          { art: 'artwork/hdmi-gaming.jpg', title: 'Harbor Run', play: true, focus: true, flag: 'Focus' },
          { art: 'wallpapers/lake.jpg', title: 'Dust Circuit', state: 'Not installed', inert: true, brackets: true, weak: true, inertTag: 'Reachable · OK does nothing' },
          { art: 'wallpapers/city.jpg', title: 'Pale Circuit', state: 'Downloading 42%', download: true, loading: true, brackets: true, weak: true },
        ],
      },
    ],
  },
};
