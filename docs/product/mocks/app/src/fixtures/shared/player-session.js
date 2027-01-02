// Data for the one playback session frames 33 / 35 / 36 all draw.
//
// Shared fixture module: it lives under fixtures/shared/ because the registry
// (src/registry.js globs ./fixtures/*.js, one frame per file) would otherwise
// take it for a frame (its `module.default.id` has no default export here).
// Paths are asset tails (src/assets.js); glyph keys name the mock set's own
// player glyphs (requested in ../../DEMAND-k.md).
//
// 33 draws the bar with both track lists closed; 35 and 36 are the same
// session with session.tracks.subtitles / session.tracks.audio open.

export const session = {
  // the full-bleed still behind the bar (the 12.0 · 5 picture, same file)
  still: 'artwork/the-last-of-us.jpg',
  title: 'The Last of Us',
  episode: 'S1 · E3',
  elapsed: '0:24:10',
  remaining: '-1:52:04',
  progress: 18, // percent of the seek bar that is filled
  // left to right along the control bar; the play/pause toggle is the large
  // button and draws the pause glyph while playing
  controls: [
    { id: 'back', glyph: 'chevron-left', label: 'Back' },
    { id: 'seek-back', glyph: 'seek-back', label: '10s' },
    { id: 'play-pause', glyph: 'pause', size: 'lg' },
    { id: 'seek-forward', glyph: 'seek-forward', label: '30s' },
  ],
  // the two capsules right of the transport, apart from it; each names the list
  // it opens and reads `${heading} · ${selected option label}`, so the caption
  // text lives in tracks[] and nowhere else
  pills: [
    { id: 'subtitles', trackId: 'subtitles' },
    { id: 'audio', trackId: 'audio' },
  ],
  tracks: {
    subtitles: {
      heading: 'Subtitles',
      options: [
        { id: 'off', label: 'Off' },
        { id: 'english', label: 'English', selected: true },
        { id: 'chinese', label: 'Chinese' },
      ],
    },
    audio: {
      heading: 'Audio',
      options: [
        { id: 'english-2-0', label: 'English 2.0' },
        { id: 'english-5-1', label: 'English 5.1', selected: true },
        { id: 'japanese-5-1', label: 'Japanese 5.1' },
      ],
    },
  },
};
