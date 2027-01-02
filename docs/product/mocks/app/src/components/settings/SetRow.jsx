import { FocusRing } from '../FocusRing.jsx';
import { focusFlag } from './focus.js';
import { ROW_ICONS } from './icons.jsx';
import { Button } from './Button.jsx';
import { Switch } from './Switch.jsx';

// SetRow - the settings entry row: the optional glyph, the label with its second
// line, then either the chevron or the control at the right end. The source row
// and the picker row are their own shapes (SourceRow.jsx, PickerRow.jsx).
//
// Props
//   variant    'set-row' (default) or 'dev-row', the device row of 70 whose `.go`
//              holds the word Connect and whose flag sits further left (v02.css)
//   icon       a glyph id from icons.jsx ('folder', 'appearance', 'plug', 'apps',
//              'tv', 'lock', 'key'); the fixture never passes an element
//   label      the row's name
//   sub        the second line
//   subError   true: `.sub.err`
//   go         the trailing text: the chevron '›', or 'Connect' on the device row
//   tag        the spec-tag annotation above the row's right end, e.g. 'v0.2 · opens 110'
//   focus      this row draws the brackets and the pill — `focus: true` + `flag`,
//              or `focus: { id, flag }` (focus.js)
//   weak       the smaller half-strength bracket: a row you can reach but that
//              does nothing (14-apps). Also what decides the bracket size here
//   idle       a row you can reach but cannot open: dimmer label (`.set-row.idle`)
//   standalone the extra room a lone entry row under a hint takes
//   control    { kind: 'switch', on, focus, flag } - the switch holds the focus
//   action     { label: 'Remove' } - the trailing button
//
// Box, padding, radius, gap and every flag anchor are mock.css per variant.
export function SetRow({
  variant = 'set-row',
  icon,
  label,
  sub,
  subError,
  go,
  tag,
  focus,
  flag,
  weak,
  idle,
  standalone,
  control,
  action,
}) {
  const className = [
    'set-row',
    variant !== 'set-row' && variant,
    focus && 'focus',
    weak && 'weak',
    idle && 'idle',
    standalone && 'standalone',
  ]
    .filter(Boolean)
    .join(' ');
  const pill = focusFlag(focus, flag);

  return (
    <div className={className}>
      {tag ? <span className="spec-tag">{tag}</span> : null}
      {focus ? <FocusRing size={weak ? 'sm' : 'lg'} /> : null}
      {pill ? <span className="flag">{pill}</span> : null}
      {icon ? ROW_ICONS[icon] : null}
      {label ? (
        <div>
          {label}
          {sub ? <div className={subError ? 'sub err' : 'sub'}>{sub}</div> : null}
        </div>
      ) : null}
      {go ? <span className="go">{go}</span> : null}
      {control?.kind === 'switch' ? <Switch {...control} /> : null}
      {action ? <Button {...action} /> : null}
    </div>
  );
}
