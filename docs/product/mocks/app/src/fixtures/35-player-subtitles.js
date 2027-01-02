// Frame fixture - data only. No markup, no classes, no sizes.
//
// 35-player-subtitles: the Subtitles pill opened, one option per row, focus in
// the list. Same session as 33/36 - see shared/player-session.js. View and
// components: app/API.md (player, PlayerBar, TrackListOverlay).
import { session } from './shared/player-session.js';

// A1: focus is in the list, on the selected option - the bar has none
const focusOption = (option) =>
  option.id === 'english' ? { ...option, focus: true, flag: 'Focus' } : option;

export default {
  id: '35-player-subtitles',
  documentTitle: 'Player — subtitles',
  view: 'player',
  sheets: ['media-playback'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 35',
    name: 'Player — subtitles',
    note: 'v0.2 — the Subtitles pill opens this list; OK picks one and returns to the bar. Focus is in the list, not the bar.',
  },
  screen: {
    ...session,
    tracks: {
      ...session.tracks,
      subtitles: {
        ...session.tracks.subtitles,
        options: session.tracks.subtitles.options.map(focusOption),
      },
    },
    // which list of session.tracks is open over the bar
    openTrackList: 'subtitles',
  },
};
