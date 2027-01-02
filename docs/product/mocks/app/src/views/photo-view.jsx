import { Frame } from '../components/Frame.jsx';
import { Screen } from '../components/Screen.jsx';
import { FocusRing } from '../components/FocusRing.jsx';
import { NextGlyph, PrevGlyph } from '../components/photo/icons.jsx';
import { asset } from '../assets.js';

// photo-view - the `photo-view` view (frame 57, v0.2 · 57 Photo view): the
// full-screen state behind 30's grid. One photograph, its EXIF date and place in
// the corner, and the next/previous chevrons.
//
// No top bar, no wallpaper, no rows: like the player (33) the screen is devoted
// to the one picture, so the frame draws the picture and nothing else. The
// focus is on the frame - the photograph's own box - which is why the brackets
// and the Focus pill wrap it (API.md §8 A1: focus is data on the element that
// draws it).
//
// It reads a fixture's `screen`:
//   variant  the screen class (`.screen.photo-view` - src/css/photo.css makes it
//            the plain viewing surface)
//   photo    { art, alt, focus } - the photograph (asset tail, see assets.js)
//            and the focus ring the frame carries
//   exif     { date, time?, place } - the two lines the corner draws: the date
//            (with the shot's time, when the file has one) and the place
//   nav      { prev, next } - the album has a photograph on that side, so that
//            chevron is drawn
//
// The picture is contained, not cropped, and its box is sized by photo.css; the
// chevrons are the design system's round control with the outline chevron, so
// they read as the player's back button does.
export default function PhotoView({ frame }) {
  const { screen } = frame;
  const { photo, exif, nav } = screen;
  const when = exif.time ? `${exif.date} · ${exif.time}` : exif.date;

  return (
    <Frame caption={frame.caption}>
      <Screen variant={screen.variant}>
        <div className="pv-stage">
          {nav?.prev ? <span className="ctl pv-nav pv-prev"><PrevGlyph /></span> : null}
          <div className={photo.focus ? 'pv-photo focus' : 'pv-photo'} data-focus-id={photo.focus?.id}>
            {photo.focus ? <FocusRing size="lg" /> : null}
            {photo.focus?.flag ? <span className="flag">{photo.focus.flag}</span> : null}
            <img src={asset(photo.art)} alt={photo.alt ?? ''} />
            <div className="pv-exif t-panel">
              <span className="pv-when">{when}</span>
              <span className="pv-where">{exif.place}</span>
            </div>
          </div>
          {nav?.next ? <span className="ctl pv-nav pv-next"><NextGlyph /></span> : null}
        </div>
      </Screen>
    </Frame>
  );
}
