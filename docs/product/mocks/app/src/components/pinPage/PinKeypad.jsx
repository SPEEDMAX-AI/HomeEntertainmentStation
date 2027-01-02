import { FocusRing } from '../FocusRing.jsx';

// PinKeypad - the 3x4 numeric pad the PIN frames draw (112, 113, and the lock
// screen's identical pad): the frames' `.key` inside `.pin-pad`.
//
// Props (Keypad props as frozen in API.md §4, §8)
//   container  the pad's class, 'pin-pad'
//   keys       [{ id, label, kind, focus, flag }], in visual row-major order
//              id     the key's own name, e.g. '1', 'back', 'ok'
//              label  the face: a digit, '⌫' (U+232B, never an icon), 'OK'
//              kind   omit for a digit; 'delete' for U+232B; 'confirm' for the
//                     one accent key (lock.css `.pin-pad .key.confirm`)
//              focus  true draws the small brackets; `flag` is the pill beside
//                     them (API.md §8 A1: no pad-level focus id)
//
// Key size, radius, fill and the focus colour swap are lock.css / mock.css `.key`.
export function PinKeypad({ container = 'pin-pad', keys = [] }) {
  return (
    <div className={container}>
      {keys.map((key) => (
        <PinKey key={key.id} {...key} />
      ))}
    </div>
  );
}

function PinKey({ label, kind = 'digit', focus, flag }) {
  const className = ['key', kind === 'confirm' && 'confirm', focus && 'focus'].filter(Boolean).join(' ');
  return (
    <span className={className}>
      {focus ? <FocusRing size="sm" /> : null}
      {focus && flag ? <span className="flag">{flag}</span> : null}
      {label}
    </span>
  );
}
