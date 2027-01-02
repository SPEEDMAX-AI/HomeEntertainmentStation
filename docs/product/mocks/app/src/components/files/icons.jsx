// The files family's glyphs - copied from the frames' own inline SVG (API.md A5,
// section 9: a family keeps its glyphs in components/<family>/icons.jsx).
//
// Every glyph is 24x24 with the frames' caps/joins; colour and size come from the
// sheet that draws it (`.fl-row .row-ico` 30 px, `.sw-ico` 96 px, a card's
// `.in-art .ico` 62 px). `strokeWidth` is per glyph: the HDMI port is 1.7 on the
// input cards (80/81) and 1.4 on the switched screen (82).
export function HdmiPortIcon({ className, strokeWidth = 1.7 }) {
  return (
    <svg className={className} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={strokeWidth} strokeLinecap="round" strokeLinejoin="round">
      <path d="M3.5 9.5h17v5a2.5 2.5 0 0 1-2.5 2.5H6a2.5 2.5 0 0 1-2.5-2.5z" />
      <path d="M7.5 9.5V6.5M12 9.5V6.5M16.5 9.5V6.5" />
    </svg>
  );
}

export function FolderIcon({ className, strokeWidth = 1.7 }) {
  return (
    <svg className={className} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={strokeWidth} strokeLinecap="round" strokeLinejoin="round">
      <path d="M3 7h7l2 3h9v9H3z" />
    </svg>
  );
}

export function FileIcon({ className, strokeWidth = 1.7 }) {
  return (
    <svg className={className} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={strokeWidth} strokeLinecap="round" strokeLinejoin="round">
      <path d="M6 3h8l4 4v14H6z" />
      <path d="M14 3v4h4" />
    </svg>
  );
}

// A fixture names the glyph (`icon: 'folder'`) and the view resolves it here
// (API.md A4: never an element in a fixture).
export const FILE_ICONS = {
  'hdmi-port': HdmiPortIcon,
  folder: FolderIcon,
  file: FileIcon,
};

export function fileIcon(name) {
  const Glyph = FILE_ICONS[name];
  if (!Glyph) throw new Error(`Unknown files glyph '${name}'. Known: ${Object.keys(FILE_ICONS).join(', ')}`);
  return Glyph;
}
