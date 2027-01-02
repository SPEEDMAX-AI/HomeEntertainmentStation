// Frame fixture - data only. No markup, no classes, no sizes.
//
// 40-smart-home: the smart home row on the home screen - a content row, not a
// page. Scenes first (no status line: a scene has no persistent state), devices
// after, max 8 from the hub. A device card's second line is the hub's readback;
// an entry that cannot act keeps its place, its name and the word the hub sent.
//
// Card props asked for by this frame beyond 01-home's template (see
// ../DEMAND-batch-l.md): `icon` for the art box instead of `art`, and the
// offline / unavailable readback on a device card.
export default {
  id: '40-smart-home',
  documentTitle: '12.0 · 16 Smart home row',
  view: 'rows',
  sheets: ['smart-home'],
  caption: {
    tag: 'SPEC',
    num: 'v1.0 · 40',
    name: 'Smart home row',
    note: 'v1.0 — a home row, not a page: scenes first, devices, max 8 from the hub. OK runs one action in place; the status text is the readback. Sixth card peeks on purpose.',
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
        title: 'Continue watching',
        meta: 5,
        cards: [
          { art: 'artwork/dune-part-two.jpg', title: 'Dune: Part Two', progress: 32 },
          { art: 'artwork/the-last-of-us.jpg', title: 'The Last of Us', progress: 68 },
          { art: 'artwork/the-batman.jpg', title: 'The Batman', progress: 61 },
          { art: 'artwork/interstellar.jpg', title: 'Interstellar', progress: 74 },
        ],
      },
      {
        title: 'Recently played',
        meta: 4,
        cards: [
          { art: 'artwork/hdmi-gaming.jpg', title: 'Harbor Run' },
          { art: 'artwork/the-batman.jpg', title: 'The Batman' },
          { art: 'wallpapers/city.jpg', title: 'Night Signal' },
          { art: 'wallpapers/lake.jpg', title: 'Still Water' },
        ],
      },
      {
        title: 'Smart home',
        meta: 8,
        specTag: 'One action in place · no panel',
        cards: [
          // Scenes. `Home` (house glyph, no status line) is drawn exactly like the
          // two scenes; whether it is a scene, a room or a shortcut is a product
          // question - the frame gives it no readback.
          { icon: 'scene', title: 'Movie night', focus: { id: 'smart-home/movie-night', flag: 'Focus' } },
          { icon: 'scene', title: 'Lights out' },
          { icon: 'home', title: 'Home' },
          // Devices: `icon` names the smart-home domain, `sub` is the hub's readback,
          // `dim` the two states that dim the glyph and the line - offline (device
          // away) and unavailable (not controllable). A device card's status line is
          // one step larger than a content card's.
          { icon: 'light', title: 'Living room lamp', sub: 'On · 50%', variant: 'sh-dev' },
          { icon: 'thermostat', title: 'Living room AC', sub: 'Cooling 24° · 26° now', variant: 'sh-dev' },
          { icon: 'fan', title: 'Ceiling fan', sub: 'On · 3', variant: 'sh-dev' },
          { icon: 'cover', title: 'Bedroom blinds', sub: 'Unavailable', variant: 'sh-dev', dim: 'unavailable' },
          { icon: 'switch', title: 'Floor lamp', sub: 'Offline', variant: 'sh-dev', dim: 'offline' },
        ],
      },
    ],
  },
};
