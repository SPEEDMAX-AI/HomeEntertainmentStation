import { QueryGlyph } from './icons.jsx';

// QueryBox - the one search field: the magnifier, the typed words and, while
// focus is still in the field, the accent caret.
//
// Props
//   text   what the user has typed, e.g. 'last'
//   caret  true draws the caret after the words (11-search-keyboard). The
//          results frame (11-search) has the D-pad on the row instead, so no
//          caret is drawn there
//
// The box's size, fill, border, radius and type, the glyph's 32 px and the
// caret's 3 x 42 are mock.css `.query-box`; mock.css also spaces the row under
// the box, so the row has to stay this element's next sibling.
export function QueryBox({ text, caret }) {
  return (
    <div className="query-box">
      <QueryGlyph />
      <span>
        {text}
        {caret ? <span className="caret" /> : null}
      </span>
    </div>
  );
}
