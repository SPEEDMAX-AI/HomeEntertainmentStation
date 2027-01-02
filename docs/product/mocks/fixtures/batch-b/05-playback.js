// Fixture — frame 05-playback.html (12.0 · 5 Playback).
// Data only: no markup, no class names, no component imports. The screen has nothing
// focusable and no chrome — the caption strip is the only thing drawn over the media.

export const frame = {
  id: '05-playback',
  documentTitle: '12.0 · 5 Playback',
  caption: {
    pill: 'SPEC',
    num: 'v0.1 · 12.0 · 5',
    screenName: 'Playback',
    note: 'Fullscreen playback. No persistent controls (the PRD defines none). Back exits to Home onto this card. Failure shows 12.0 · 6.',
  },
  layers: [
    {
      kind: 'media',
      // the artwork fills the frame edge to edge, behind the caption strip as well
      artwork: '/artwork/the-last-of-us.jpg',
      item: { id: 'last-of-us', name: 'The Last of Us' },
      controls: null, // the PRD defines none; no scrub bar, no title, no pills
      focus: null,
    },
  ],
};

export default frame;
