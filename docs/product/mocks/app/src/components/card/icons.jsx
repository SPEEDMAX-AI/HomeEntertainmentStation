// The icon-art card's glyphs, as components. Geometry and per-glyph paint
// attributes are copied verbatim from the frames' own inline <svg> (API.md §4,
// §8 A5): the mock set's own glyphs, not an icon package.
//
// Each glyph is drawn at the class its frame gives it - `.lv-ico` 62 px in a
// live card, `.va-ico` 54 px in the viewAll tile, `.ico` 62 px in a smart-home
// or input/folder art box - so a component takes that class from the art box it
// lands in instead of carrying a size. The smart-home glyphs carry no paint
// attributes of their own: mock.css `.ico` strokes them and
// smart-home.css `.ico .knob` fills the two knobs.

export function SceneIcon({ className }) {
  return (
    <svg className={className} viewBox="0 0 24 24">
      <path d="M11.4 4.2l1.7 4.2 4.2 1.7-4.2 1.7-1.7 4.2-1.7-4.2L5.5 10.1l4.2-1.7Z" />
      <path d="M18.2 14.8l.8 1.9 1.9.8-1.9.8-.8 1.9-.8-1.9-1.9-.8 1.9-.8Z" />
    </svg>
  );
}

export function HomeIcon({ className }) {
  return (
    <svg className={className} viewBox="0 0 24 24">
      <path d="M3.5 11.2 12 4.6l8.5 6.6" />
      <path d="M6 10.6V19.4h12v-8.8" />
      <path d="M10.4 19.4v-4.6h3.2v4.6" />
    </svg>
  );
}

export function LightIcon({ className }) {
  return (
    <svg className={className} viewBox="0 0 24 24">
      <path d="M12 3.5a6 6 0 0 0-3.5 10.9V17h7v-2.6A6 6 0 0 0 12 3.5Z" />
      <path d="M9.6 20.2h4.8" />
    </svg>
  );
}

export function ThermostatIcon({ className }) {
  return (
    <svg className={className} viewBox="0 0 24 24">
      <path d="M12 4.8a2 2 0 0 0-2 2v7.1a3.6 3.6 0 1 0 4 0V6.8a2 2 0 0 0-2-2Z" />
      <circle className="knob" cx="12" cy="16.9" r="1.6" />
      <path d="M12 9v6.4" />
    </svg>
  );
}

export function FanIcon({ className }) {
  return (
    <svg className={className} viewBox="0 0 24 24">
      <g transform="translate(12 12)">
        <circle r="2" />
        <path d="M0-2.4C.9-4.2 2.6-7.2 4.6-6.4 6.2-5.8 5.6-3.4 3.2-2.4 2.2-2 .9-2.1 0-2.4Z" />
        <path transform="rotate(120)" d="M0-2.4C.9-4.2 2.6-7.2 4.6-6.4 6.2-5.8 5.6-3.4 3.2-2.4 2.2-2 .9-2.1 0-2.4Z" />
        <path transform="rotate(240)" d="M0-2.4C.9-4.2 2.6-7.2 4.6-6.4 6.2-5.8 5.6-3.4 3.2-2.4 2.2-2 .9-2.1 0-2.4Z" />
      </g>
    </svg>
  );
}

export function CoverIcon({ className }) {
  return (
    <svg className={className} viewBox="0 0 24 24">
      <rect x="4" y="4.5" width="16" height="14" rx="2" />
      <path d="M4 8.6h16M4 12.5h16M4 16.4h16" />
    </svg>
  );
}

export function SwitchIcon({ className }) {
  return (
    <svg className={className} viewBox="0 0 24 24">
      <rect x="3" y="8.2" width="18" height="7.6" rx="3.8" />
      <circle className="knob" cx="15.6" cy="12" r="2.1" />
    </svg>
  );
}

export function TvIcon({ className }) {
  return (
    <svg
      className={className}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.6"
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      <rect x="3" y="5" width="18" height="12" rx="2" />
      <path d="M8.5 20h7M12 17v3" />
    </svg>
  );
}

export function ChevronRightIcon({ className }) {
  return (
    <svg
      className={className}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.8"
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      <path d="M9.5 5l7 7-7 7" />
    </svg>
  );
}

// 80/81 / 90: an input source's port and the folder / file entries
// (DEMAND-batch-n §1). batch b's demand doc names the same port glyph `port`.
export function HdmiPortIcon({ className }) {
  return (
    <svg
      className={className}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.7"
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      <path d="M3.5 9.5h17v5a2.5 2.5 0 0 1-2.5 2.5H6a2.5 2.5 0 0 1-2.5-2.5z" />
      <path d="M7.5 9.5V6.5M12 9.5V6.5M16.5 9.5V6.5" />
    </svg>
  );
}

export function FolderIcon({ className }) {
  return (
    <svg
      className={className}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.7"
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      <path d="M3 7h7l2 3h9v9H3z" />
    </svg>
  );
}

export function FileIcon({ className }) {
  return (
    <svg
      className={className}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.7"
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      <path d="M6 3h8l4 4v14H6z" />
      <path d="M14 3v4h4" />
    </svg>
  );
}

// The one mapping both the fixture data and the sheets agree on (DEMAND-batch-l
// §3): a glyph name selects its component, the art box class the frames draw it
// in, and the class that box sizes the svg with. The card's own family class
// (.card.lv / .card.va / .card.sh-dev) stays the fixture's `variant` word.
const PORT = { Glyph: HdmiPortIcon, art: 'in-art', glyphClass: 'ico' };

export const CARD_GLYPHS = {
  scene: { Glyph: SceneIcon, art: 'sh-art', glyphClass: 'ico' },
  home: { Glyph: HomeIcon, art: 'sh-art', glyphClass: 'ico' },
  light: { Glyph: LightIcon, art: 'sh-art', glyphClass: 'ico' },
  thermostat: { Glyph: ThermostatIcon, art: 'sh-art', glyphClass: 'ico' },
  fan: { Glyph: FanIcon, art: 'sh-art', glyphClass: 'ico' },
  cover: { Glyph: CoverIcon, art: 'sh-art', glyphClass: 'ico' },
  switch: { Glyph: SwitchIcon, art: 'sh-art', glyphClass: 'ico' },
  tv: { Glyph: TvIcon, art: 'lv-art', glyphClass: 'lv-ico' },
  'chevron-right': { Glyph: ChevronRightIcon, art: 'va-art', glyphClass: 'va-ico' },
  'hdmi-port': PORT,
  port: PORT,
  folder: { Glyph: FolderIcon, art: 'in-art', glyphClass: 'ico' },
  file: { Glyph: FileIcon, art: 'in-art', glyphClass: 'ico' },
};

export function cardGlyph(name) {
  const glyph = CARD_GLYPHS[name];
  if (!glyph) {
    throw new Error(
      `Unknown card glyph '${name}'. Known: ${Object.keys(CARD_GLYPHS).sort().join(', ')}`,
    );
  }
  return glyph;
}
