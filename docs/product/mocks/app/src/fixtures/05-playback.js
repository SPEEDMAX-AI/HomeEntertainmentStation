// Frame fixture - data only. No markup, no class names, no colour, no font size, no radius.
//
// 05-playback (v0.1 · 12.0 · 5): fullscreen playback. One picture, no chrome,
// no persistent controls (the PRD defines none).
//
// Frozen API (API.md §3, §8/A3, §9): the `stage` view - `screen.stage` is the
// full-bleed image under the caption strip.
export default {
  id: '05-playback',
  documentTitle: '12.0 · 5 Playback',
  view: 'stage',
  caption: {
    tag: 'SPEC',
    num: 'v0.1 · 12.0 · 5',
    name: 'Playback',
    note: 'Fullscreen playback. No persistent controls (the PRD defines none). Back exits to Home onto this card. Failure shows 12.0 · 6.',
  },
  screen: {
    stage: 'artwork/the-last-of-us.jpg',
  },
};
