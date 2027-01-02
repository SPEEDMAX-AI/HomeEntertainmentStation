import { FocusRing } from '../FocusRing.jsx';
import { asset } from '../../assets.js';

// VideoRow - one personal video in frame 22's list (`.vrow`): a 16:9 thumbnail,
// the title with its "Added …" line and the unfinished bar, and the duration at
// the right end.
//
// Props
//   thumb           asset tail for the thumbnail, e.g. 'wallpapers/lake.jpg'
//   thumbPosition   artwork crop passed inline to the <img>, e.g. 'center top'
//   title           the video name
//   sub             the date line, e.g. 'Added 3 May'
//   progress        0-100, present only for an unfinished video -> the bar
//                   (`.vbar`); a finished row draws no track at all
//   duration        e.g. '12:41'
//   focus           { id, flag } - this row is the focused one (API.md A1):
//                   small brackets and the light pill inside the row
//
// Box, padding and radius are the list-row framing in media.css `.vrow`; the
// pill sits at 38/20 inside the row (media.css `.vrow .flag`) - the host owns
// the position (API.md §2). A bar is never a percentage string (README 1).
export function VideoRow({ thumb, thumbPosition, title, sub, progress, duration, focus }) {
  return (
    <article className={focus ? 'vrow focus' : 'vrow'}>
      {focus ? <FocusRing size="sm" /> : null}
      {focus ? <span className="flag">{focus.flag}</span> : null}
      <div className="vthumb">
        <img src={asset(thumb)} style={thumbPosition ? { objectPosition: thumbPosition } : undefined} alt="" />
      </div>
      <div className="vbody">
        <div className="vtitle">{title}</div>
        {sub ? <div className="vsub">{sub}</div> : null}
        {progress != null ? <div className="vbar"><i style={{ width: `${progress}%` }} /></div> : null}
      </div>
      {duration ? <span className="vdur">{duration}</span> : null}
    </article>
  );
}
