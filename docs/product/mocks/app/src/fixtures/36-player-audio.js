// Frame fixture - data only. No markup, no classes, no sizes.
//
// 36-player-audio: the Audio pill opened, one option per row, focus in the
// list. Same session as 33/35 - see shared/player-session.js. View and
// components: app/API.md (player, PlayerBar, TrackListOverlay).
import { session } from './shared/player-session.js';

// A1: focus is in the list, on the selected option - the bar has none
const focusOption = (option) =>
  option.id === 'english-5-1' ? { ...option, focus: true, flag: 'Focus' } : option;

export default {
  id: '36-player-audio',
  documentTitle: 'Player — audio',
  view: 'player',
  sheets: ['media-playback'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 36',
    name: 'Player — audio',
    note: 'v0.2 — the Audio pill opens this list; OK picks one and returns to the bar. Focus is in the list, not the bar.',
  },
  screen: {
    ...session,
    tracks: {
      ...session.tracks,
      audio: {
        ...session.tracks.audio,
        options: session.tracks.audio.options.map(focusOption),
      },
    },
    // which list of session.tracks is open over the bar
    openTrackList: 'audio',
  },
};
