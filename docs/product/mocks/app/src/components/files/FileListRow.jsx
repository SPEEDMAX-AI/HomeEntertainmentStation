import { FocusRing } from '../FocusRing.jsx';
import { fileIcon } from './icons.jsx';

// FileListRow - one row of a folder's contents: the glyph, the item's own name,
// and either the › chevron (it can be opened) or the hub's reason pill (it cannot
// be previewed). 91-files-browser draws five of them, and 92's dialog stands in
// front of the same rows.
//
// Box, gap, chevron and pill placement are v02.css `.fl-row*`; the row's framing
// (surface, border, radius) reads the --row-* tokens in components/files/files.css
// so the deferred v0.3 unframing stays one token edit (API.md section 5 C).
//
// Props
//   icon      glyph name in components/files/icons.jsx: 'folder' | 'file'
//   label     the folder's or file's own name (a file keeps its extension)
//   go        the trailing chevron text, '›', when the row can be opened
//   state     the hub's reason pill ('Can’t preview'); it replaces the chevron
//   focus     { id, flag } on the focused row (API.md A1); `flag` is the pill text
//   brackets  true: draw the half-strength mark on a row that is not itself
//             focused, paired with `weak`
//   weak      true: .weak - the brackets drop to the small half-strength size
//   inert     true: reachable but cannot be opened; dims the label
//
// Focus follows the same rules as Card: the focused row takes the large ring and
// the flag, an inert unfocused row the small weak ring, and a row behind a dialog
// draws nothing because that fixture's rows carry no focus/brackets/weak.
export function FileListRow({ icon, label, go, state, focus, brackets, weak, inert }) {
  const Glyph = fileIcon(icon);
  const ring = Boolean(focus) || brackets;
  const className = ['fl-row', focus && 'focus', inert && 'inert', weak && 'weak'].filter(Boolean).join(' ');

  return (
    <div className={className} data-focus-id={focus?.id}>
      {ring ? <FocusRing size={weak ? 'sm' : 'lg'} /> : null}
      {focus?.flag ? <span className="flag">{focus.flag}</span> : null}
      <Glyph className="row-ico" />
      <div>{label}</div>
      {go ? <span className="go">{go}</span> : null}
      {state ? <span className="state">{state}</span> : null}
    </div>
  );
}
