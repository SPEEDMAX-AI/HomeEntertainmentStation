// Frame fixture - data only. No markup, no classes, no sizes.
//
// v0.2 · 60 Retro row: Continue watching above, HomeRow.kind = RETRO below. A game
// with no core or no BIOS keeps its place, dims, carries the hub's reason badge and
// takes the small half-strength bracket. The words are ../60-retro-row.html's.
//
// The two blocked cards need one thing Card does not do yet: derive the art dim
// from `reason` (.card.retro.no-core / .no-bios in v02.css). See DEMAND-batch-m.md.
export default {
  id: '60-retro-row',
  documentTitle: 'v0.2 · 60 Retro row',
  view: 'rows',
  sheets: ['v02'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 60',
    name: 'Retro row',
    note: "HomeRow.kind = RETRO: games, not emulators. A game with no core or no BIOS takes the small half-strength bracket and the hub's reason badge.",
  },
  screen: {
    topBar: { clock: '21:15' },
    rows: [
      {
        title: 'Continue watching',
        meta: 5,
        cards: [
          { art: 'artwork/dune-part-two.jpg', title: 'Dune: Part Two', progress: 32 },
          { art: 'artwork/the-last-of-us.jpg', title: 'The Last of Us', progress: 68 },
          { art: 'artwork/the-batman.jpg', title: 'The Batman', progress: 61 },
          { art: 'wallpapers/lake.jpg', title: 'Still Water', progress: 15 },
        ],
      },
      {
        title: 'Retro',
        meta: 4,
        // The review pill that sits in the row heading (not UI text).
        specTag: 'Games, not emulators · reason said at cataloguing',
        cards: [
          // A game the hub can start: ordinary card.
          { variant: 'retro', art: 'artwork/hdmi-sports.jpg', title: 'Harbour Run ’94' },
          // `reason` is the hub's runnable.reasonCode and stays the source word;
          // the dim class it selects (.card.retro.no-core) travels on `variant`,
          // the slot Card documents for a row's extra card classes.
          {
            variant: 'retro no-core',
            art: 'wallpapers/lake.jpg',
            title: 'Castle Maze',
            reason: 'missing-core',
            state: 'Missing core',
          },
          // Focused: reachable, cannot start. Small half-strength brackets (weak)
          // and OK says why - frame 61.
          {
            variant: 'retro no-bios',
            art: 'wallpapers/city.jpg',
            title: 'Night Racer',
            reason: 'missing-bios',
            state: 'Missing BIOS',
            focus: { id: 'retro/night-racer', flag: 'Focus · OK says why' },
            weak: true,
          },
          { variant: 'retro', art: 'artwork/hdmi-gaming.jpg', title: 'Pixel Kingdoms' },
        ],
      },
    ],
  },
};
