// The icon-set glyphs of 08-appearance, copied from the frame's own inline SVG.
//
// 08 draws three glyphs in a `.glyphs` row to preview an icon set: set A is the
// outline set, set B the filled one (mock.css `.ico` / `.ico.solid`). Size,
// stroke width, the round caps and the fill all come from mock.css, so the
// frames' `<svg>` carries a viewBox and nothing else - do not add width or
// height here, `.ico` is 24 px and `.glyphs .ico` 28 px.
//
// Set A's third glyph and set B's third glyph carry their dots as circles: on A
// they are filled inline (the outline glyph has no fill to inherit), on B they
// take the fill from `.ico.solid`, so they must NOT carry fill="currentColor"
// or the dots are painted twice over.

function Ico({ solid, children }) {
  return (
    <svg className={solid ? 'ico solid' : 'ico'} viewBox="0 0 24 24">
      {children}
    </svg>
  );
}

function SetA() {
  return (
    <>
      <Ico><path d="M3 7h7l2 3h9v10H3z" /></Ico>
      <Ico><path d="M4 6h16v3H4zM4 11h16v3H4zM4 16h10v3H4z" /></Ico>
      <Ico>
        <path d="M4 7h16M4 12h16M4 17h16" />
        <circle cx="9" cy="7" r="2.2" fill="currentColor" stroke="none" />
        <circle cx="15" cy="12" r="2.2" fill="currentColor" stroke="none" />
        <circle cx="7" cy="17" r="2.2" fill="currentColor" stroke="none" />
      </Ico>
    </>
  );
}

function SetB() {
  return (
    <>
      <Ico solid><path d="M3 7h7l2 3h9v10H3z" /></Ico>
      <Ico solid><path d="M7 5h14v8H7zM3 9h4v8H3z" /></Ico>
      <Ico solid>
        <path d="M3 8h18v2H3zM3 16h18v2H3z" />
        <circle cx="15" cy="9" r="2.4" />
        <circle cx="9" cy="17" r="2.4" />
      </Ico>
    </>
  );
}

// A fixture names the set ('set-a' / 'set-b'); this is the name -> element map.
export const ICON_SETS = {
  'set-a': SetA,
  'set-b': SetB,
};
