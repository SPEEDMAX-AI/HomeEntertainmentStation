import { FocusRing } from '../FocusRing.jsx';

// Keypad - the lock screen's 3x4 numeric pad: the same `.key` primitive the
// search keyboard uses, inside lock.css's `.pin-pad` (three columns, the PIN
// pad's own key size).
//
// Props
//   keys      [{ id, label, kind, focus }]
//               label  the face: '1'..'9', '0', 'OK', and the character U+232B
//                      (⌫) for delete - never an SVG icon (API.md §4)
//               kind   'confirm' draws the pad's one accent key (OK); omitted
//                      on the digit keys
//               focus  { id, flag } on the focused key: small brackets plus the
//                      light pill whose text is `flag` (API.md §8 A1 - no
//                      standalone flag prop)
//   weak      true: the focused key's brackets drop to 45 % (mock.css `.weak`)
//   disabled  true: lock.css `.pin-pad.off` - whole pad dimmed, keys stay on
//             screen, the focused key stays visibly focused, OK loses the accent
//
// Key face, radius, fill and the focus colour swap are mock.css `.key`; the PIN
// pad geometry and the disabled look are lock.css `.pin-pad`. Nothing here
// decides a colour, size or radius.
export function Keypad({ keys = [], weak = false, disabled = false }) {
  return (
    <div className={disabled ? 'pin-pad off' : 'pin-pad'}>
      {keys.map((key) => <Key key={key.id} weak={weak} {...key} />)}
    </div>
  );
}

function Key({ label, kind, focus, weak }) {
  const className = [
    'key',
    kind === 'confirm' && 'confirm',
    focus && weak && 'weak',
    focus && 'focus',
  ]
    .filter(Boolean)
    .join(' ');

  return (
    <span className={className}>
      {focus ? <FocusRing size="sm" /> : null}
      {focus ? <span className="flag">{focus.flag}</span> : null}
      {label}
    </span>
  );
}
