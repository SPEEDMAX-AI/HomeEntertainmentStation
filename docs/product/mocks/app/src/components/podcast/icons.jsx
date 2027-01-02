// Glyphs of the podcast family (frames 54-56), the frames' own inline SVGs.
//
// One glyph so far: the played check an episode row carries when the episode has
// been listened to. It is drawn in mock.css's `.ico` voice - fill none, stroke
// currentColor at 1.8 with round caps - which is the mock set's outline glyph
// style, not an icon package.
//
// No ICONS map: nothing in a fixture names this glyph (it is the episode row's
// own mark, not card art), so it stays out of the shared name -> element table
// and is imported by the component that draws it.

export function PlayedGlyph() {
  return (
    <svg className="ico" viewBox="0 0 24 24">
      <path d="M5 12.4l4.6 4.6L19 7.4" />
    </svg>
  );
}
