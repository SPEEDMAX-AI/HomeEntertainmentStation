import { FocusRing } from '../FocusRing.jsx';
import { focusFlag } from './focus.js';
import { ROW_ICONS } from './icons.jsx';

// PickerRow - one candidate folder on the Add folder page (`mock.css .picker`):
// the folder glyph and the folder's name, nothing else. No path, no chevron - OK
// adds the focused one and returns to Content sources.
//
// Props
//   icon   a glyph id ('folder')
//   label  the folder's name, the only thing on screen
//   focus  this row draws the small brackets and the pill inside its right end
//   flag   the pill text, 'Focus'
//
// The candidate list is short by construction (an empty one is another frame),
// so a row carries no count and no second line.
export function PickerRow({ icon, label, focus, flag }) {
  const pill = focusFlag(focus, flag);
  return (
    <div className={focus ? 'picker focus' : 'picker'}>
      {focus ? <FocusRing size="sm" /> : null}
      {pill ? <span className="flag">{pill}</span> : null}
      {icon ? ROW_ICONS[icon] : null}
      <span>{label}</span>
    </div>
  );
}
