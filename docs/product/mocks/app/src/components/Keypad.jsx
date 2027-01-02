import { FocusRing } from './FocusRing.jsx';

// Keypad - the on-screen keyboard (11-search-keyboard) and the lock screen's PIN
// pad, which is the same `.key` primitive in a different container.
//
// Props
//   container  'kb' (default)  - the search alphabet grid, read from `rows`
//              'pin-pad'       - the lock screen pad, read from `keys`
//   rows       [{ keys: [Key], offset: 'mid' | 'low' }] for the alphabet grid
//   keys       [Key] for the flat pad
//
// A Key is { label, width, focus, flag }:
//   label  the face, e.g. 'Q', '123', '⌫', 'OK'
//   width  'w2' | 'w3' | 'w4' | 'w5' - the wide keys, sized in mock.css
//   focus  true: brackets and the pill you pass in `flag`
//   flag   the light pill above the key, e.g. 'Focus'
//
// Key size, radius, fill and the focus colour swap are mock.css `.key`.
export function Keypad({ container = 'kb', rows = [], keys = [] }) {
  if (container !== 'kb') {
    return <div className={container}>{keys.map((key, index) => <Key key={index} {...key} />)}</div>;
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

export function Key({ label, width, focus, flag }) {
  const className = ['key', width, focus && 'focus'].filter(Boolean).join(' ');
  return (
    <span className={className}>
      {focus ? <FocusRing size="sm" /> : null}
      {flag ? <span className="flag">{flag}</span> : null}
      {label}
    </span>
  );
}
