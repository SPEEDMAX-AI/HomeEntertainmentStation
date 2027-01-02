// Frame fixture - data only. No markup, no classes, no sizes.
//
// 50-live-rows: HomeRow.kind = LIVE - one row per group, and the home carries at
// most five of them (R6 #3): Favourites, Recent and the **three** playlist groups
// with the most channels (ties in playlist order). Every other group stays
// reachable on the Live TV page. A card is a channel: no poster art, so the art
// box carries the channel number the hub sends (live.number) and a stroked TV
// glyph. The second line is the hub's now, the bar its progress. Every row ends
// in its viewAll card, which opens that group's channels (51).
//
// Card props asked for by this frame beyond 01-home's template (see
// ../DEMAND-batch-l.md): the live channel card (icon art + `number`, second line
// as `sub`, its progress), the `viewAll` card that ends each row, and a channel
// the hub has no programme for - its card keeps its place and loses the bar.
export default {
  id: '50-live-rows',
  documentTitle: 'v0.2 · 50 Live rows',
  view: 'rows',
  sheets: ['live'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 50',
    name: 'Live rows',
    note: 'HomeRow.kind = LIVE, capped: Favourites + Recent + the top 3 groups by channel count; the rest stay in Live TV. Card = channel, bar = progressMs.',
  },
  screen: {
    // Three live rows plus the channel sub-line need the tighter scroller
    // live.css gives `.screen.live-home`, or the third row's second line lands
    // under the caption strip.
    variant: 'live-home',
    topBar: {
      wordmark: 'Station',
      search: {},
      settings: {},
      net: { online: true },
      clock: '21:15',
    },
    rows: [
      {
        title: 'Favourites',
        meta: 5,
        specTag: 'Capped: Favourites + Recent + top 3 groups · rest in Live TV',
        cards: [
          { variant: 'lv', icon: 'live-tv', number: 1, title: 'News 24', sub: 'News at nine', progress: 55, focus: { id: 'favourites/ch-1', flag: 'Focus' } },
          { variant: 'lv', icon: 'live-tv', number: 12, title: 'Sport 1', sub: 'Harbour derby', progress: 30 },
          { variant: 'lv', icon: 'live-tv', number: 20, title: 'Cinema One', sub: 'Late feature', progress: 8 },
          { variant: 'lv', icon: 'live-tv', number: 31, title: 'Nature HD', sub: 'Rivers of the north', progress: 72 },
          { variant: 'va', title: 'All 5' },
        ],
      },
      {
        title: 'Recent',
        meta: 4,
        cards: [
          { variant: 'lv', icon: 'live-tv', number: 12, title: 'Sport 1', sub: 'Harbour derby', progress: 30 },
          { variant: 'lv', icon: 'live-tv', number: 1, title: 'News 24', sub: 'News at nine', progress: 55 },
          { variant: 'lv', icon: 'live-tv', number: 20, title: 'Cinema One', sub: 'Late feature', progress: 8 },
          { variant: 'va', title: 'All 4' },
        ],
      },
      {
        title: 'News',
        meta: 42,
        cards: [
          { variant: 'lv', icon: 'live-tv', number: 2, title: 'World Desk', sub: 'Europe tonight', progress: 45 },
          { variant: 'lv', icon: 'live-tv', number: 3, title: 'Harbour News', sub: 'Tonight at six', progress: 63 },
          // The hub sent no programme for this one: no bar, and the second line says so.
          { variant: 'lv', icon: 'live-tv', number: 4, title: 'Weather Now', sub: 'No programme info', noEpg: true },
          { variant: 'lv', icon: 'live-tv', number: 5, title: 'Money Hour', sub: 'Markets close', progress: 20 },
          { variant: 'va', title: 'All 42' },
        ],
      },
    ],
  },
};
