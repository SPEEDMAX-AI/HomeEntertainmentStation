// Frame fixture - data only. No markup, no classes, no sizes.
//
// 12.0 · 5 Playback: fullscreen playback with no persistent controls (the PRD
// defines none) and nothing focusable. The screen is one artwork and no chrome -
// the review strip is the only thing drawn over it.
//
// `view: 'stage'` and `screen.stage` are the shape this frame needs and the
// layer does not have yet (src/views/index.js has `rows` only); the data is
// here, the view is a shared-layer decision - see app/DEMAND-b.md.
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
