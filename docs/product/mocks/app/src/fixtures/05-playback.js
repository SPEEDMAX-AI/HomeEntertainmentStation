// Frame fixture - data only. No markup, no classes, no sizes, no colour, no
// font size, no radius.
//
// 12.0 · 5 Playback: fullscreen playback with no persistent controls (the PRD
// defines none) and nothing focusable. The screen is one artwork and no chrome -
// the review strip is the only thing drawn over it, and the media runs full
// height under that strip.
//
// `view: 'stage'` is still open against API.md: §3 has no view for a full-bleed
// still with no chrome (`player` is 33 with its control bar, `livePlaying` is 53
// with its LIVE strip, both pass 3), and batch b is pass 2. See
// app/DEMAND-batch-b.md - the name is free to change, the data is one asset path.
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
