// Frame fixture - data only. No markup, no classes, no sizes.
//
// 33-player: the player with its control bar summoned over the picture
// (docs/product/mocks/NOTES-photos-music-player.md, 12.0 · 15). The playback
// session is shared with 35 and 36 - see shared/player-session.js. View and
// components: app/API.md (player, PlayerBar, ControlButton, TrackPill).
import { session } from './shared/player-session.js';

// A1: focus is data on the element that draws it - here the play/pause button
const focusControl = (control) =>
  control.id === 'play-pause' ? { ...control, focus: true, flag: 'Focus' } : control;

export default {
  id: '33-player',
  documentTitle: 'v0.2 · 12.0 · 15 Player',
  view: 'player',
  sheets: ['media-playback'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 33',
    name: 'Player',
    note: 'v0.2 — Up summons this bar over the picture; 5 s idle hides it. OK pauses or resumes, 10 s back, 30 s forward; the two pills open 35 and 36.',
  },
  screen: {
    ...session,
    controls: session.controls.map(focusControl),
    // both track lists closed; the two pills just name the current choice
    openTrackList: null,
  },
};
