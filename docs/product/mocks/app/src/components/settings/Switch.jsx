import { FocusRing } from '../FocusRing.jsx';
import { focusFlag } from './focus.js';

// Switch - the on/off control a settings row carries at its right end. The
// switch holds the focus, not the row: the brackets and the pill wrap the switch
// (`mock.css .switch-wrap`).
//
// Props
//   on     true: `.switch.on`
//   focus  the control draws the ring (the row does not) - `focus: true` + `flag`
//          or `focus: { id, flag }`, see focus.js
//   flag   the pill text, e.g. 'Focus'
//
// Size comes from mock.css `.set-row .switch` (66x36) over the design system's
// `.switch`; the small bracket size is the control's own.
export function Switch({ on, focus, flag }) {
  const pill = focusFlag(focus, flag);
  return (
    <span className={focus ? 'switch-wrap focus' : 'switch-wrap'}>
      {focus ? <FocusRing size="sm" /> : null}
      {pill ? <span className="flag">{pill}</span> : null}
      <span className={on ? 'switch on' : 'switch'} />
    </span>
  );
}
