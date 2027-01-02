// Button - the one action 08-appearance draws under its last group, the
// secondary button `Restore defaults`.
//
// Props
//   label  the button's text
//
// Nothing in the frame focuses it and it carries no pill. `.btn` and
// `.btn-secondary` are the design system's (speed.css); `.restore` is mock.css -
// it is what gives this button its 62 px height, its inset and its top margin,
// and the `.hit, .remove, .restore` rule what gives it its type. A second
// button shape would bring its own class; this family only draws this one.
export function Button({ label }) {
  return <span className="btn btn-secondary restore">{label}</span>;
}
