// Frame fixture - data only. No markup, no class names, no colour, no font size,
// no radius.
//
// 62-game-detail (v0.2 · 62): one game's page in the shape 21 draws a series -
// the veiled hero art, the 2:3 Steam capsule, the hero text and the read-only
// rail - with the game's own facts: name, description, release date,
// developer / publisher and genres.
//
// Frozen API (API.md): view `game-detail` (its own view file, API.md §9); the
// backdrop art goes through the screen's `backdrop` and the veil stays media.css;
// the capsule is `Poster`'s `detail` variant; the rail is `Rail`; the genres are
// the detail family's `Chip`.
//
// There is **no Play action and no focus stop** in this frame: the phase shows
// the Steam library, it does not launch it (domain 07 keeps the launch plan to
// the hub, and this mock phase is display only). `studio` is its own field and
// its own line rather than a fourth meta item, because developer and publisher
// are two facts that the store page keeps apart.
export default {
  id: '62-game-detail',
  documentTitle: 'v0.2 · 62 Game detail',
  view: 'game-detail',
  sheets: ['media'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 62',
    name: 'Game detail',
    note: 'v0.2 — Steam library entry: hero art, name, description, release date, developer / publisher, genres. Display only: launch is out of scope this phase.',
  },
  screen: {
    variant: 'backdrop',
    backdrop: 'artwork/hdmi-gaming.jpg',
    topBar: {
      wordmark: 'Station',
      search: {},
      settings: {},
      net: { online: true },
      clock: '21:15',
    },
    poster: {
      // the 2:3 capsule that goes in the 2:3 slot; the veil behind it is the
      // 16:9 still itself (assets/crops/make-crops.py cuts the capsule)
      src: 'crops/2x3-hdmi-gaming.jpg',
      alt: 'Harbor Run key art',
    },
    title: 'Harbor Run',
    // joined with the separator dot; the release date and the source, because on
    // a game page the year alone says less than the date the store shipped it
    meta: ['Released 12 March 2021', 'Steam'],
    studio: { developer: 'Harbor Works', publisher: 'Station Publishing' },
    // the store description, as the hub caches it; the blank line between the
    // blocks is what makes it paragraphs (see views/game-detail.jsx)
    overview:
      'Tide, timber and a stubborn engine: haul salvage across a flooded archipelago before the water turns. Each run is one season — eight wrecks, one boat, and a storm that arrives at dusk. What you bring back decides what the harbour will sell you next, and what it will let you keep.\n\n' +
      'Simple, until the third wreck fills your hold and the tide starts pulling the other way. Every wreck is hand-built and every engine can be patched on open water; the charts you draw as you go are the only ones you keep.\n\n' +
      'Play alone, or hand a second controller to someone on the same boat. No run ends in a fail screen — it ends at the dock, with a bill, and the harbour opens the next morning either way.',
    // genres are facts about the game, not a picker: read-only chips, none active
    genres: ['Action', 'Adventure', 'Indie', 'Single player'],
    // read-only rail: a game has no versions to play (nothing here is focusable)
    rail: {
      heading: 'Steam',
      specTag: 'Read-only · not focusable',
      blocks: [
        { kind: 'note', text: 'Steam library entry. Product details are cached by the hub.' },
        { kind: 'note', text: 'Display only in this phase: there is no Play action on this page.' },
      ],
    },
  },
};
