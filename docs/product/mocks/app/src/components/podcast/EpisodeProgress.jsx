// EpisodeProgress - the progress row on 56, an episode playing. It is the same
// row as media/TrackProgress on 32 - elapsed time, the accent fill in its track,
// the second time outside it - drawn here because a podcast page names what is
// LEFT of the episode, not the episode's length: the right-hand time is
// `remaining`, and passing it as `duration` would say the wrong thing in the
// fixture.
//
// Props
//   elapsed    the time played so far ('12:04')
//   remaining  the time left ('-36:18'), drawn in --ink-2 via `.val.muted`
//   value      the percent the frame draws (25) - passed through from the
//              fixture rather than derived from the two times, as on 32
//
// `.np-progress`, `.val`, `.track` and the accent fill are media-playback.css,
// so this row sits exactly where 32's does.
export function EpisodeProgress({ elapsed, remaining, value }) {
  return (
    <div className="np-progress">
      <span className="val">{elapsed}</span>
      <span className="track"><i style={{ width: `${value}%` }} /></span>
      <span className="val muted">{remaining}</span>
    </div>
  );
}
