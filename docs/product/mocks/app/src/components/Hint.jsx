// Hint - the one line under a page or a list that says how the hub behaves
// (12.0·42 the other folder on this share, 12.0·80 the input labels, 12.0·7 the
// remove note).
//
// Props
//   text     the sentence
//   variant  the sheet's modifier class for that line, e.g. 'sh-hint' (42),
//            'in-hint' (80), 'dev-hint' (70). Its position and spacing belong to
//            that sheet; the base `.hint` line is mock.css
//
// API §8 A4 spells the fixture field `hint: { text, variant }`.
export function Hint({ text, variant }) {
  return <p className={variant ? `hint ${variant}` : 'hint'}>{text}</p>;
}
