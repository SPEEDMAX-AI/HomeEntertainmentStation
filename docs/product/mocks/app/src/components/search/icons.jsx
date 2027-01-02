// The search family's glyphs. Only the one this family draws: the magnifier in
// the query box. The top bar has its own copy inside the shared TopBar.
//
// Geometry verbatim from the frames' own <svg>; the stroke, the colour and the
// 32 px size are mock.css `.ico` / `.query-box .ico`, so the markup carries the
// class and the two shapes and nothing else.
export function QueryGlyph() {
  return (
    <svg className="ico" viewBox="0 0 24 24">
      <circle cx="11" cy="11" r="7" />
      <path d="M20 20l-3.5-3.5" />
    </svg>
  );
}
