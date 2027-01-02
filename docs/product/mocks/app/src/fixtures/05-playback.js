// Frame fixture - data only. No markup, no classes, no sizes, no colour, no
// font size, no radius.
//
// 12.0 · 5 Playback: fullscreen playback with no persistent controls (the PRD
// defines none) and nothing focusable. The screen is one artwork and no chrome -
// the review strip is the only thing drawn over it, and the media runs full
// height under that strip.
//
// API.md A3: `view: 'stage'` - 05-playback, one full-bleed image and no chrome,
// confirmed for pass 2. `screen.stage` holds the one asset path; the media runs
// full height and the review strip is the only thing drawn over it.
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
