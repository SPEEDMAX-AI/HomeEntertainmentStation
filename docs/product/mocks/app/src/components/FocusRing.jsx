// FocusRing - the design system's four-corner dot-matrix half-brackets
// (speed.css `.bk` / `.bk-lg`). Rendered as a child of the element that takes
// focus: a card's tile, a settings row, a button, a key, a dialog action.
//
// Props
//   size  'lg' (default) - cards, panels, dialogs, full-strength rows (32 px arms)
//         'sm'           - buttons, choices, keys, and the weak focus a card keeps
//                          when it can be reached but not run (15 px arms, 45 %)
//
// The brackets are drawn from --bracket-ink, so the mark itself is design-system
// CSS: nothing here decides colour or geometry.
export function FocusRing({ size = 'lg' }) {
  const corner = size === 'sm' ? 'bk' : 'bk bk-lg';
  return (
    <>
      <span className={`${corner} tl`} />
      <span className={`${corner} tr`} />
      <span className={`${corner} bl`} />
      <span className={`${corner} br`} />
    </>
  );
}
