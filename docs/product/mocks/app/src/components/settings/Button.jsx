// Button - the trailing button a settings row carries. In this family that is
// the source row's Remove.
//
// Props
//   label  the button's words, 'Remove'
//   kind   the mock.css hook that sizes it: 'remove' (62 px tall, padding 0 24,
//          and the `.remove .flag` anchor for the focus-on-button case)
//
// The design system's `.btn` + `.btn-secondary` carry the shape; nothing here
// decides a colour or a size. A fixture writes `action: { label: 'Remove' }`.
export function Button({ label, kind = 'remove' }) {
  return <span className={`btn btn-secondary ${kind}`}>{label}</span>;
}
