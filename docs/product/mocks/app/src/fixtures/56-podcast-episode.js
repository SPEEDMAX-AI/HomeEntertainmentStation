// Frame fixture - data only. No markup, no classes, no colour, no font size, no
// radius.
//
// 56-podcast-episode (v0.2 · 56): an episode playing. It is 32-now-playing's page
// as a podcast variant: the show's cover (1:1, where 32 has the album sleeve),
// the episode name as the hero, the show and the episode's date on the line under
// it, the progress row and the three round transport buttons.
//
// view 'podcast-episode' is src/views/podcast-episode.jsx. There is no queue
// panel: a podcast episode has no track list, so 32's `.np-queue` has nothing to
// hold and the body runs the full width.
//
// `progress` is the same row as 32's with one difference - the right-hand time is
// what is LEFT of the episode ('-36:18'), not its length, which is why the field
// is `remaining` (components/podcast/EpisodeProgress.jsx). `value` is the percent
// the frame draws (25), not derived from the two times, as on 32.
//
// `controls` are 32's three transport glyph ids: previous / pause / next step
// between episodes. Focus is `{ id, flag }` on the pause button, the element that
// draws the ring (API.md §8 A1: element-scoped for a control).
//
// The episode and its date are the first row of 55's episode group, so the three
// podcast frames read as one journey: the row on 54, the show on 55, the episode
// on 56.
export default {
  id: '56-podcast-episode',
  documentTitle: 'v0.2 · 56 Podcast episode',
  view: 'podcast-episode',
  sheets: ['media-playback'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 56',
    name: 'Podcast episode',
    note: "v0.2 — the episode playing: 32's page with the show's cover and no queue - a podcast has no track list. The second time is what is left.",
  },
  screen: {
    topBar: {
      wordmark: 'Station',
      search: {},
      settings: {},
      net: { online: true },
      clock: '21:15',
    },
    episode: {
      // the show's cover, the same tile crop 54 and 55 draw
      art: 'wallpapers/original-2.jpg',
      sheetTile: 1,
      kicker: 'Now playing',
      title: 'The bridge that nobody crosses',
      showLine: 'The Slow Signal · 14 March 2024',
      progress: { elapsed: '12:04', remaining: '-36:18', value: 25 },
      controls: [
        { id: 'previous' },
        { id: 'pause', size: 'lg', focus: { id: 'control:pause', flag: 'Focus' } },
        { id: 'next' },
      ],
    },
  },
};
