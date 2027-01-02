import { FocusRing } from '../FocusRing.jsx';
import { CONTROL_GLYPHS } from './icons.jsx';

// ControlButton - the round transport button on 32 (media-playback.css `.ctl`:
// 96 px, `--chip-bg` + 1 px `--border`, pill radius). The middle button of the
// three is the 116 px `lg` one. The focus bracket is the small `.bk` and the
// Focus pill sits under the circle (`.np-controls .flag`), so it never covers
// the glyph.
//
// Props
//   id      'previous' | 'pause' | 'next' - resolves the frame's own glyph
//   size    'lg' for the 116 px button
//   focus   { id, flag } on the focused button (API.md A1)

export function ControlButton({ id, size, focus }) {
  const Glyph = CONTROL_GLYPHS[id];
  if (!Glyph) throw new Error(`ControlButton: no glyph for control '${id}'`);

  return (
    <span className={['ctl', size === 'lg' && 'lg', focus && 'focus'].filter(Boolean).join(' ')} data-focus-id={focus?.id}>
      {focus ? <FocusRing size="sm" /> : null}
      <Glyph />
      {focus?.flag ? <span className="flag">{focus.flag}</span> : null}
    </span>
  );
}
