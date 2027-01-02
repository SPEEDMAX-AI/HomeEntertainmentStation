// Hint - the line under a page's controls. On the PIN pages it is the
// `.lock-hint` rule (lock.css): centred on the lock screen, left-aligned under
// `.pin-page`, no text shadow.
//
// Props
//   text     the sentence
//   variant  the CSS rule the frame uses: 'lock-hint'
//
// Size, colour and max width are lock.css `.lock-hint`.
export function Hint({ text, variant = 'lock-hint' }) {
  return <p className={variant}>{text}</p>;
}
