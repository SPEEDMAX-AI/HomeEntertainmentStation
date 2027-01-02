// TrackProgress - the now-playing progress row on 32: elapsed time, the accent
// fill in its track, duration. The track is media-playback.css `.track` (8 px,
// pill-rounded, `--track-bg` + `--accent` fill) and is the same shape 33's
// player bar uses; the timestamps sit outside it in the narrow serif.
//
// Props
//   elapsed   left time as the frame writes it ('1:12')
//   duration  right time ('3:08'), drawn in --ink-2 via `.val.muted`
//   value     the percent the frame draws (38). Passed through from the fixture
//             rather than derived from the two times: 1:12 of 3:08 rounds to
//             38.3 %, and the frame draws a whole percent.

export function TrackProgress({ elapsed, duration, value }) {
  return (
    <div className="np-progress">
      <span className="val">{elapsed}</span>
      <span className="track"><i style={{ width: `${value}%` }} /></span>
      <span className="val muted">{duration}</span>
    </div>
  );
}
