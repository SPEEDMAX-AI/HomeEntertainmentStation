// Frame fixture - data only. No markup, no classes, no sizes, no colour.
//
// 12.0 · 14 Videos (empty): a Videos row whose folder is connected but holds no
// videos, so the row draws the one centred panel instead of a card strip. Copy
// is the hub's sentence; there is no body, no hint and no action, so the panel
// is focused with no flag - the inert pill says why (`.inert-tag`) and the ring
// stays half strength (`weak`). A box with no source shows 12.0·3 instead.
//
// The 1040 px panel and its 58 px title are media.css `.videos-empty .entry`,
// which is why this frame links that sheet and nothing else.
export default {
  id: '22-videos-empty',
  documentTitle: 'v0.2 · 12.0 · 14 Videos (empty)',
  view: 'videosEmpty',
  sheets: ['media'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 22',
    name: 'Videos — empty',
    note: 'v0.2 — folder connected, no videos: No videos in this folder yet. No action, so the bracket is weak; a box with no source uses 12.0·3.',
  },
  screen: {
    variant: 'videos-empty',
    topBar: {
      wordmark: 'Station',
      search: {},
      settings: {},
      net: { online: true },
      clock: '21:15',
    },
    row: {
      title: 'Videos',
      specTag: 'Empty state · a folder is connected, so no Add content card',
    },
    panel: {
      title: 'No videos in this folder yet.',
      focus: { id: 'videos/empty-folder' },
      weak: true,
      inertTag: 'Focus · no action defined yet',
    },
  },
};
