import { FocusRing } from '../FocusRing.jsx';
import { PLAYER_GLYPHS } from './icons.jsx';

// ControlButton - one circular transport button on the player's control bar
// (frames 33, 35, 36; the frames' `.ctl`).
//
// Props
//   glyph   glyph id: 'chevron-left' | 'seek-back' | 'pause' | 'seek-forward'
//   label   the short word under the glyph, e.g. 'Back', '10s'; omitted on the
//           large play/pause button
//   size    'lg' for the 116 px play/pause button; omitted for the 96 px ones
//   focus   true: brackets and the pill you pass in `flag`
//   flag    the light pill text, e.g. 'Focus'
//
// The circle's size, fill, border and gap are media-playback.css `.ctl`; the
// brackets wrap the square box (`.bk`, the small ring) and the flag sits centred
// below the button (`.pl-controls .flag`), so the host draw needs no geometry.
export function ControlButton({ glyph, label, size, focus, flag }) {
  const Glyph = PLAYER_GLYPHS[glyph];
  const className = ['ctl', size, focus && 'focus'].filter(Boolean).join(' ');

  return (
    <span className={className}>
      {focus ? <FocusRing size="sm" /> : null}
      {Glyph ? <Glyph /> : null}
      {label ? <span className="num">{label}</span> : null}
      {flag ? <span className="flag">{flag}</span> : null}
    </span>
  );
}
