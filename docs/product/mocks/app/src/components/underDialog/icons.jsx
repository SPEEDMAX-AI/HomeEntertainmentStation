// Batch b's underDialog family glyphs.
//
// components/icons.jsx merges every `components/<family>/icons.jsx` ICONS map at
// load, so a glyph a family needs is dropped in here - the shared file stays
// read-only (API.md §9).
//
// hdmi-port: the port glyph of an input card (80-input-row, 81-input-failed),
// drawn on `.in-art` as `class="ico"` at stroke 1.7 with round caps and joins,
// exactly as the frames' own inline SVG has it. It is the `.ico` of an input
// card, not the `.row-ico` device glyph the settings rows use (`tv`).
function HdmiPortIcon() {
  return (
    <svg className="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.7" strokeLinecap="round" strokeLinejoin="round">
      <path d="M3.5 9.5h17v5a2.5 2.5 0 0 1-2.5 2.5H6a2.5 2.5 0 0 1-2.5-2.5z" />
      <path d="M7.5 9.5V6.5M12 9.5V6.5M16.5 9.5V6.5" />
    </svg>
  );
}

export const ICONS = { 'hdmi-port': HdmiPortIcon };
