// Hint - the explanatory line under a settings group or a page.
//
// Props
//   text     the sentence
//   variant  extra class the sheet owns: 'dev-hint' on 70 (v02.css gives it its
//            own top margin). Omit for the plain `.hint`.
//
// A fixture may write `hint: '…'` or `hint: { text, variant }` (API.md §8 A4);
// the view spreads the object form and this component takes the two fields.
export function Hint({ text, variant }) {
  return <p className={variant ? `hint ${variant}` : 'hint'}>{text}</p>;
}
