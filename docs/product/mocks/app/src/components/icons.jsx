// The frames' inline SVGs, as components. The geometry is the frames' own
// (`stroke-width`, `viewBox`, path data) - these are the mock set's glyphs, not
// an icon package, so an icon here draws exactly what the frame drew.
//
// This file holds the shared base glyphs. A family adds its own in
// components/<family>/icons.jsx (`export const ICONS = { name: Glyph }`) and they
// are merged in below, so a glyph registers by file and needs no shared edit
// (API §9). A family icons.jsx declares only its own glyphs - it imports nothing
// from here.
//
// A fixture carries the name (`icon: 'tv'`), never an element (API §8 A4); views
// resolve it with `icon(name)`.
//
// SearchIcon / SettingsIcon size themselves in the top bar (.tv-ic is 40 px);
// ErrorIcon is the 46 px red circled ! of the cannot-play dialog (.err-ico).

export function SearchIcon() {
  return (
    <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8">
      <circle cx="11" cy="11" r="7" />
      <path d="M20 20l-3.5-3.5" />
    </svg>
  );
}

export function SettingsIcon() {
  return (
    <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
      <circle cx="12" cy="12" r="3.2" />
      <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z" />
    </svg>
  );
}

export function ErrorIcon() {
  return (
    <svg className="err-ico" width="46" height="46" viewBox="0 0 16 16" fill="none">
      <circle cx="8" cy="8" r="6.5" stroke="currentColor" strokeWidth="1.3" />
      <path d="M8 4.6V8.6" stroke="currentColor" strokeWidth="1.4" strokeLinecap="round" />
      <circle cx="8" cy="11.2" r="0.85" fill="currentColor" />
    </svg>
  );
}

export const ICONS = {
  search: SearchIcon,
  settings: SettingsIcon,
  error: ErrorIcon,
  // The row icons the settings pages, the folder picker and the device rows draw
  // (.row-ico in mock.css). Path data and caps/joins are the frames' own.
  folder: FolderIcon,
  'folder-plus': FolderPlusIcon,
  plug: PlugIcon,
  sliders: SlidersIcon,
  grid: GridIcon,
  tv: TvIcon,
  lock: LockIcon,
  padlock: PadlockIcon,
  // Icon-art cards (40 smart home, 50 live). The tv here is the live channel's
  // .lv-ico; the .row-ico device glyph above keeps the name `tv`.
  'live-tv': LiveTvIcon,
  'chevron-right': ChevronRightIcon,
  scene: SceneIcon,
  home: HomeIcon,
  light: LightIcon,
  thermostat: ThermostatIcon,
  fan: FanIcon,
  cover: CoverIcon,
  switch: SwitchIcon,
};

// Row icons: class="row-ico" with the frame's own stroke-width and caps.
function RowIcon({ strokeLinecap, strokeLinejoin, children }) {
  return (
    <svg className="row-ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap={strokeLinecap} strokeLinejoin={strokeLinejoin}>
      {children}
    </svg>
  );
}

function FolderIcon() {
  return <RowIcon strokeLinecap="round" strokeLinejoin="round"><path d="M3 7h7l2 3h9v9H3z" /></RowIcon>;
}

function FolderPlusIcon() {
  return <RowIcon strokeLinecap="round" strokeLinejoin="round"><path d="M3 7h7l2 3h9v9H3z" /><path d="M12 13h6M15 10v6" /></RowIcon>;
}

function PlugIcon() {
  return <RowIcon strokeLinecap="round" strokeLinejoin="round"><path d="M9 3v6M15 3v6M6 9h12v3a6 6 0 0 1-12 0zM12 18v3" /></RowIcon>;
}

function SlidersIcon() {
  return (
    <RowIcon strokeLinecap="round">
      <path d="M4 7h16M4 12h16M4 17h16" />
      <circle cx="9" cy="7" r="2.2" fill="currentColor" stroke="none" />
      <circle cx="15" cy="12" r="2.2" fill="currentColor" stroke="none" />
      <circle cx="7" cy="17" r="2.2" fill="currentColor" stroke="none" />
    </RowIcon>
  );
}

function GridIcon() {
  return (
    <RowIcon>
      <rect x="3" y="3" width="7" height="7" rx="1" />
      <rect x="14" y="3" width="7" height="7" rx="1" />
      <rect x="3" y="14" width="7" height="7" rx="1" />
      <rect x="14" y="14" width="7" height="7" rx="1" />
    </RowIcon>
  );
}

function TvIcon() {
  return <RowIcon strokeLinecap="round" strokeLinejoin="round"><rect x="2.5" y="5" width="19" height="12.5" rx="2" /><path d="M8.5 20.5h7M12 17.5v3" /></RowIcon>;
}

function LockIcon() {
  return <RowIcon strokeLinecap="round" strokeLinejoin="round"><rect x="4.5" y="10.5" width="15" height="9.5" rx="2" /><path d="M8 10.5V8a4 4 0 0 1 8 0v2.5" /></RowIcon>;
}

function PadlockIcon() {
  return <RowIcon strokeLinecap="round" strokeLinejoin="round"><path d="M12 4.5a3.5 3.5 0 0 0-3.5 3.5v1H7.5v11h9v-11h-1V8A3.5 3.5 0 0 0 12 4.5Z" /><circle cx="12" cy="14" r="1.4" /></RowIcon>;
}

// Icon-art card glyphs: the frames' own classes (.lv-ico, .va-ico, .ico), so the
// box size and the two-tone `.knob` fill come from the sheet, not from here.
function LiveTvIcon() {
  return (
    <svg className="lv-ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round">
      <rect x="3" y="5" width="18" height="12" rx="2" />
      <path d="M8.5 20h7M12 17v3" />
    </svg>
  );
}

function ChevronRightIcon() {
  return (
    <svg className="va-ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
      <path d="M9.5 5l7 7-7 7" />
    </svg>
  );
}

// Smart-home device glyphs draw inside `.art.sh-art`; mock.css `.ico` supplies
// fill:none, stroke:currentColor and the 1.8 stroke, so these carry no stroke
// attributes of their own. `knob` is the filled dot smart-home.css paints.
function SceneIcon() {
  return (
    <svg className="ico" viewBox="0 0 24 24">
      <path d="M11.4 4.2l1.7 4.2 4.2 1.7-4.2 1.7-1.7 4.2-1.7-4.2L5.5 10.1l4.2-1.7Z" />
      <path d="M18.2 14.8l.8 1.9 1.9.8-1.9.8-.8 1.9-.8-1.9-1.9-.8 1.9-.8Z" />
    </svg>
  );
}

function HomeIcon() {
  return (
    <svg className="ico" viewBox="0 0 24 24">
      <path d="M3.5 11.2 12 4.6l8.5 6.6" />
      <path d="M6 10.6V19.4h12v-8.8" />
      <path d="M10.4 19.4v-4.6h3.2v4.6" />
    </svg>
  );
}

function LightIcon() {
  return (
    <svg className="ico" viewBox="0 0 24 24">
      <path d="M12 3.5a6 6 0 0 0-3.5 10.9V17h7v-2.6A6 6 0 0 0 12 3.5Z" />
      <path d="M9.6 20.2h4.8" />
    </svg>
  );
}

function ThermostatIcon() {
  return (
    <svg className="ico" viewBox="0 0 24 24">
      <path d="M12 4.8a2 2 0 0 0-2 2v7.1a3.6 3.6 0 1 0 4 0V6.8a2 2 0 0 0-2-2Z" />
      <circle className="knob" cx="12" cy="16.9" r="1.6" />
      <path d="M12 9v6.4" />
    </svg>
  );
}

function FanIcon() {
  return (
    <svg className="ico" viewBox="0 0 24 24">
      <g transform="translate(12 12)">
        <circle r="2" />
        <path d="M0-2.4C.9-4.2 2.6-7.2 4.6-6.4 6.2-5.8 5.6-3.4 3.2-2.4 2.2-2 .9-2.1 0-2.4Z" />
        <path transform="rotate(120)" d="M0-2.4C.9-4.2 2.6-7.2 4.6-6.4 6.2-5.8 5.6-3.4 3.2-2.4 2.2-2 .9-2.1 0-2.4Z" />
        <path transform="rotate(240)" d="M0-2.4C.9-4.2 2.6-7.2 4.6-6.4 6.2-5.8 5.6-3.4 3.2-2.4 2.2-2 .9-2.1 0-2.4Z" />
      </g>
    </svg>
  );
}

function CoverIcon() {
  return (
    <svg className="ico" viewBox="0 0 24 24">
      <rect x="4" y="4.5" width="16" height="14" rx="2" />
      <path d="M4 8.6h16M4 12.5h16M4 16.4h16" />
    </svg>
  );
}

function SwitchIcon() {
  return (
    <svg className="ico" viewBox="0 0 24 24">
      <rect x="3" y="8.2" width="18" height="7.6" rx="3.8" />
      <circle className="knob" cx="15.6" cy="12" r="2.1" />
    </svg>
  );
}

// Input and folder cards (80, 81, 82, 90): `.art.in-art` + `.ico`, stroke 1.7 in
// the frames' own attributes rather than the 1.8 mock.css `.ico` gives the
// smart-home glyphs. The HDMI port is the input source; the folder is the files
// row's entry - 1.7 here, where the settings row's `folder` is a 1.8 `.row-ico`.
function HdmiPortIcon() {
  return (
    <svg className="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.7" strokeLinecap="round" strokeLinejoin="round">
      <path d="M3.5 9.5h17v5a2.5 2.5 0 0 1-2.5 2.5H6a2.5 2.5 0 0 1-2.5-2.5z" />
      <path d="M7.5 9.5V6.5M12 9.5V6.5M16.5 9.5V6.5" />
    </svg>
  );
}

function CardFolderIcon() {
  return (
    <svg className="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.7" strokeLinecap="round" strokeLinejoin="round">
      <path d="M3 7h7l2 3h9v9H3z" />
    </svg>
  );
}

const familyGlyphs = import.meta.glob('./*/icons.jsx', { eager: true });
for (const module of Object.values(familyGlyphs)) Object.assign(ICONS, module.ICONS ?? {});

// Card-art glyphs: the ones an art box draws instead of artwork (`.ico` at
// 62 px, `.lv-ico`, `.va-ico`). Kept apart from ICONS because two names exist in
// both worlds with different geometry and stroke width - `folder` is a 1.8
// `.row-ico` in a settings row and a 1.7 `.ico` on a files card (90) - so the
// host component picks the map: a list row calls icon(), a Card calls cardIcon().
export const CARD_ICONS = {
  'hdmi-port': HdmiPortIcon,
  folder: CardFolderIcon,
};

// A Card's glyph: the card-art map first, then the shared one (live-tv, the
// chevron, and the smart-home glyphs live in ICONS).
export function cardIcon(name) {
  const Glyph = CARD_ICONS[name] ?? ICONS[name];
  if (!Glyph) {
    console.warn(`icons.jsx: no glyph named "${name}"`);
    return null;
  }
  return <Glyph />;
}

// An unknown name warns and draws nothing, rather than taking a frame down.
export function icon(name) {
  const Glyph = ICONS[name];
  if (!Glyph) {
    console.warn(`icons.jsx: no glyph named "${name}"`);
    return null;
  }
  return <Glyph />;
}
