// Glyphs of the photo view (frame 57): the two chevrons that step to the next
// and previous photograph.
//
// `media-playback.css` does the drawing: `.ctl > .ico` is 38 px and
// `.ctl > .ico.line` is the one outline glyph (stroke 2.2, round caps and
// joins), which is the player's back chevron on 33 - the same mark and the same
// path data, mirrored for the other direction and sized by the same rule. The
// frames write no width/height on the <svg>, so neither do these.
//
// No ICONS map: the fixture never names a chevron, the photo view draws both
// sides itself, so these stay out of the shared name -> element table (a
// `chevron-right` here would shadow the va card's glyph in components/icons.jsx).

export function PrevGlyph() {
  return (
    <svg className="ico line" viewBox="0 0 24 24">
      <path d="M14 5l-7 7 7 7" />
    </svg>
  );
}

export function NextGlyph() {
  return (
    <svg className="ico line" viewBox="0 0 24 24">
      <path d="M10 5l7 7-7 7" />
    </svg>
  );
}
