/* v0.2 · 53 — Live, playing.
   Data only, transcribed from docs/product/mocks/53-live-playing.html (reference PNG:
   53-live-playing.png). Fullscreen live: no standard chrome, no rows, no dialog.
   Asset paths follow the src/data/launcher.js idiom (app-root relative). */

export default {
  id: '53-live-playing',

  caption: {
    pill: 'SPEC',
    num: 'v0.2 · 53',
    screen: 'Live — playing',
    sentence:
      'Fullscreen live: the LIVE mark and now/next come from the hub. No seek bar and no pause on live in v0.2; Back goes back to 51.',
  },

  // Fullscreen picture, so the top bar (brand, Search, Settings, Online, clock) is not drawn.
  topBar: null,

  // Nothing on this screen is focusable.
  focused: null,

  rows: [],
  dialog: null,

  live: {
    // Placeholder still for the match that is on air; the hub sends the stream, not a poster.
    picture: '/artwork/hdmi-sports.jpg',
    onAir: {
      badge: 'Live', // accent pill with a dot; --accent means “on now”
      // live.number is optional — the hub only sends it for some channels
      channel: { number: 12, name: 'Sport 1' },
    },
    // now / next are computed by the hub; the shell does not parse the EPG.
    now: { title: 'Harbour derby', time: '22:00–22:50' },
    next: { label: 'Next', title: 'Match review', at: '22:50' },
    // v0.2 live has no catch-up and no timeshift: no seek bar, no pause, no subtitle
    // or audio pills. Recorded as an explicit null so a port cannot invent them.
    transport: null,
  },
};
