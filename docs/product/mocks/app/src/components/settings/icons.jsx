// The settings family's row glyphs (API.md §9: glyphs live per family).
//
// Geometry is the frames' own - the same viewBox, stroke-width and per-glyph
// cap / join as the hand-written SVG in each frame - never an icon package.
// No width or height here: `.row-ico` in mock.css sizes them (26 px, 30 px inside
// a `.set-row`), which is how the frames draw them.
//
// A glyph is a row element, so a fixture names it by id (`icon: 'folder'`) and
// the row component looks it up here.
const ROW = {
  className: 'row-ico',
  viewBox: '0 0 24 24',
  fill: 'none',
  stroke: 'currentColor',
  strokeWidth: 1.8,
};

export const ROW_ICONS = {
  // content sources: the settings row and the candidate rows of 07-add-folder
  folder: (
    <svg {...ROW} strokeLinecap="round" strokeLinejoin="round">
      <path d="M3 7h7l2 3h9v9H3z" />
    </svg>
  ),
  // the Add folder entry row
  'folder-plus': (
    <svg {...ROW} strokeLinecap="round" strokeLinejoin="round">
      <path d="M3 7h7l2 3h9v9H3z" />
      <path d="M12 13h6M15 10v6" />
    </svg>
  ),
  // appearance: three sliders with their knobs
  appearance: (
    <svg {...ROW} strokeLinecap="round">
      <path d="M4 7h16M4 12h16M4 17h16" />
      <circle cx="9" cy="7" r="2.2" fill="currentColor" stroke="none" />
      <circle cx="15" cy="12" r="2.2" fill="currentColor" stroke="none" />
      <circle cx="7" cy="17" r="2.2" fill="currentColor" stroke="none" />
    </svg>
  ),
  // plugins: the sample plugin, on the settings row and on 13-plugins itself
  plug: (
    <svg {...ROW} strokeLinecap="round" strokeLinejoin="round">
      <path d="M9 3v6M15 3v6M6 9h12v3a6 6 0 0 1-12 0zM12 18v3" />
    </svg>
  ),
  // apps: four squares, no caps or joins in the frame's own svg
  apps: (
    <svg {...ROW}>
      <rect x="3" y="3" width="7" height="7" rx="1" />
      <rect x="14" y="3" width="7" height="7" rx="1" />
      <rect x="3" y="14" width="7" height="7" rx="1" />
      <rect x="14" y="14" width="7" height="7" rx="1" />
    </svg>
  ),
  // devices: the Android TV on the settings row and on 70
  tv: (
    <svg {...ROW} strokeLinecap="round" strokeLinejoin="round">
      <rect x="2.5" y="5" width="19" height="12.5" rx="2" />
      <path d="M8.5 20.5h7M12 17.5v3" />
    </svg>
  ),
  // lock screen: the padlock on 12a and on 110's switch row
  lock: (
    <svg {...ROW} strokeLinecap="round" strokeLinejoin="round">
      <rect x="4.5" y="10.5" width="15" height="9.5" rx="2" />
      <path d="M8 10.5V8a4 4 0 0 1 8 0v2.5" />
    </svg>
  ),
  // change PIN: the key beside it
  key: (
    <svg {...ROW} strokeLinecap="round" strokeLinejoin="round">
      <path d="M12 4.5a3.5 3.5 0 0 0-3.5 3.5v1H7.5v11h9v-11h-1V8A3.5 3.5 0 0 0 12 4.5Z" />
      <circle cx="12" cy="14" r="1.4" />
    </svg>
  ),
};
