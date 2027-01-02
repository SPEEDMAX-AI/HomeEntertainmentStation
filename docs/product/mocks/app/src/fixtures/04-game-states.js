// Frame fixture - data only. No markup, no classes, no sizes.
//
// 12.0 · 4 Game states: one row of games in the `games` card size, three card
// states in it - installed (starts, play mark), not installed (`inert` + badge)
// and downloading (`loading` + badge + bar). The two non-runnable cards stay
// reachable: they dim, carry a short reason badge and the small half-strength
// ring, and this frame draws that ring although neither is focused (`brackets`).
export default {
  id: '04-game-states',
  documentTitle: '12.0 · 4 Game states',
  view: 'rows',
  sheets: [],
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
          { art: 'artwork/hdmi-gaming.jpg', title: 'Harbor Run', play: true, focus: { id: 'recent-games:harbor-run', flag: 'Focus' } },
          { art: 'wallpapers/lake.jpg', title: 'Dust Circuit', state: 'Not installed', inert: true, weak: true, brackets: true, inertTag: 'Reachable · OK does nothing' },
          { art: 'wallpapers/city.jpg', title: 'Pale Circuit', state: 'Downloading 42%', download: true, loading: true, weak: true, brackets: true },
        ],
      },
    ],
  },
};
