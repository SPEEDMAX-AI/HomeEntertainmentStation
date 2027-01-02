import { ControlButton } from './ControlButton.jsx';
import { TrackPill } from './TrackPill.jsx';

// PlayerBar - the bar the player rises over the picture when Up summons it
// (frames 33, 35, 36): the title + episode head, the seek row and the transport
// with the two track pills.
//
// Props
//   title, episode        the head line (`.pl-name`, `.pl-ep`)
//   elapsed, remaining    the two serif times either side of the seek track
//   progress              0-100, the seek fill's width (`.track i`)
//   controls              ControlButton props, left to right
//   pills                 [{ id, trackId }] - the capsules after the transport
//   tracks                { [trackId]: { heading, options } } - TrackPill's data
//
// Position (bottom 120, 88 px sides), the head's baseline gap, the seek row's
// 24 px gap and the transport's 28 px offset are media-playback.css `.pl-ui`,
// `.pl-head`, `.pl-progress`, `.pl-controls`.
export function PlayerBar({ title, episode, elapsed, remaining, progress, controls, pills, tracks }) {
  return (
    <div className="pl-ui">
      <div className="pl-head">
        <span className="pl-name">{title}</span>
        <span className="pl-ep">{episode}</span>
      </div>
      <div className="pl-progress">
        <span className="val">{elapsed}</span>
        <span className="track">
          <i style={{ width: `${progress}%` }} />
        </span>
        <span className="val muted">{remaining}</span>
      </div>
      <div className="pl-controls">
        {controls.map((control) => (
          <ControlButton key={control.id} {...control} />
        ))}
        <span className="pl-tracks">
          {pills.map((pill) => (
            <TrackPill key={pill.id} track={tracks[pill.trackId]} />
          ))}
        </span>
      </div>
    </div>
  );
}
