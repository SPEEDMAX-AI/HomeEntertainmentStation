// Frame fixture - data only. No markup, no classes, no sizes.
//
// v0.2 · 53 Live, playing: the picture, the LIVE mark and the now/next strip the
// hub sends. No standard chrome, no rows, nothing focusable. The words are
// ../53-live-playing.html's.
//
// `view: 'live'` is not in src/views/index.js at stage 0: the fullscreen live
// shape is asked for in DEMAND-batch-m.md.
export default {
  id: '53-live-playing',
  documentTitle: 'v0.2 · 53 Live playing',
  view: 'live',
  sheets: ['live'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 53',
    name: 'Live — playing',
    note: 'Fullscreen live: the LIVE mark and now/next come from the hub. No seek bar and no pause on live in v0.2; Back goes back to 51.',
  },
  // Fullscreen picture, so there is no top bar (and no Search, Settings,
  // network status or clock).
  screen: { topBar: null },
  live: {
    // Placeholder still of the match that is on air, as in the frame.
    picture: 'artwork/hdmi-sports.jpg',
    onAir: {
      // The accent pill with a dot: accent means "on now".
      badge: 'Live',
      // live.number is optional in the wire; the hub sends it for this channel.
      channel: { number: 12, name: 'Sport 1' },
    },
    // now / next are computed by the hub; the shell does not parse the EPG.
    now: { title: 'Harbour derby', time: '22:00–22:50' },
    next: { label: 'Next', title: 'Match review', at: '22:50' },
    // v0.2 live has no catch-up and no timeshift: no seek bar, no pause, no
    // subtitle or audio pills. `null` records that so a port cannot invent them.
    transport: null,
  },
};
