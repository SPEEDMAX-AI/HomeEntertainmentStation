import { FocusRing } from '../FocusRing.jsx';

// ActionButton - the detail page's primary action: the design system's
// `.btn .hit` shape, `.btn-primary` for the accent fill, and the small
// brackets + pill when it holds the focus.
//
// Props
//   label  the button text, e.g. 'Continue S01E03'
//   kind   the design system's button class: 'btn-primary' (default),
//          'btn-secondary', 'btn-quiet'
//   focus  { id, flag } - this button is the focused element (API.md A1):
//          small brackets and the light pill whose text is `flag`
//
// Same markup as Dialog's action; the pill sits outside the button to the right
// (media.css `.actions .hit .flag`) - the host owns the position (API.md §2).
// Height, padding and type are mock.css `.hit` / speed.css `.btn`.
export function ActionButton({ label, kind = 'btn-primary', focus }) {
  const className = ['btn', kind, 'hit', focus && 'focus'].filter(Boolean).join(' ');
  return (
    <span className={className}>
      {focus ? <FocusRing size="sm" /> : null}
      {label}
      {focus ? <span className="flag">{focus.flag}</span> : null}
    </span>
  );
}
