// Frame fixture - data only. No markup, no classes, no sizes.
//
// 53-live-playing: fullscreen live. The LIVE mark and the now / next strip come
// from the hub (the shell does not read a local clock); no seek bar and no pause
// on live in v0.2, and Back goes back to 51. The still is a stand-in for the
// picture that is on air.
//
// `view: 'livePlaying'` and the `LivePlayer` component are batch l's own
// (API.md §9); the marks' sizes, the veil and the text shadows are live.css.
export default {
  id: '53-live-playing',
  documentTitle: 'v0.2 · 53 Live playing',
  view: 'livePlaying',
  sheets: ['live'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 53',
    name: 'Live — playing',
    note: 'Fullscreen live: the LIVE mark and now/next come from the hub. No seek bar and no pause on live in v0.2; Back goes back to 51.',
  },
  screen: {
    picture: 'artwork/hdmi-sports.jpg',
    pill: 'Live',
    channel: { number: '12', name: 'Sport 1' },
    now: { title: 'Harbour derby', timeRange: '22:00–22:50' },
    next: { label: 'Next', title: 'Match review', at: '22:50' },
  },
};
