import { FocusRing } from './FocusRing.jsx';

// Keypad - the on-screen keyboard (11-search-keyboard) and the lock screen's PIN
// pad, which is the same `.key` primitive in a different container.
//
// Props
//   container  'kb' (default)  - the search alphabet grid, read from `rows`
//              'pin-pad'       - the lock screen pad, read from `keys`; any
//                                container class works, e.g. 'pin-pad off'
//   rows       [{ keys: [Key], offset: 'mid' | 'low' }] for the alphabet grid
//   keys       [Key] for the flat pad
//   disabled   true: the pad is out (429 cooldown) - the container takes `.off`
//              and pressing does nothing
//
// A Key is { label, kind, width, focus, weak, flag }:
//   label  the face, e.g. '5', 'Q', '123', 'OK', or the delete character U+232B -
//          never an icon (API §4)
//   kind   'digit' (default - no class) | 'confirm' (.key.confirm, the one accent
//          key on a PIN pad)
//   width  'w2' | 'w3' | 'w4' | 'w5' - the wide alphabet keys, sized in mock.css
//   focus  { id, flag } - this key is the focused one (id is element-scoped:
//          'key:5'); see Card.jsx
//   weak   true: .weak - the smaller half-strength ring (103 cooldown)
//   flag   the light pill above the key, e.g. 'Focus'
//
// Key size, radius, fill and the focus colour swap are mock.css `.key`.
export function Keypad({ container = 'kb', rows = [], keys = [], disabled }) {
  if (container !== 'kb') {
    const className = [container, disabled && 'off'].filter(Boolean).join(' ');
    return <div className={className}>{keys.map((key, index) => <Key key={index} {...key} />)}</div>;
  }

  return (
    <div className="kb">
      {rows.map((row, index) => (
        <div key={index} className={row.offset ? `kb-row ${row.offset}` : 'kb-row'}>
          {row.keys.map((key, keyIndex) => <Key key={keyIndex} {...key} />)}
        </div>
      ))}
    </div>
  );
}

export function Key({ label, kind = 'digit', width, focus, weak, flag }) {
  const className = ['key', kind === 'confirm' && 'confirm', width, weak && 'weak', focus && 'focus']
    .filter(Boolean)
    .join(' ');
  const pill = focus?.flag ?? flag;
  return (
    <span className={className} data-focus-id={focus?.id}>
      {focus ? <FocusRing size="sm" /> : null}
      {pill ? <span className="flag">{pill}</span> : null}
      {label}
    </span>
  );
}
