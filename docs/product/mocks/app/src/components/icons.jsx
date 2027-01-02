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
};

const familyGlyphs = import.meta.glob('./*/icons.jsx', { eager: true });
for (const module of Object.values(familyGlyphs)) Object.assign(ICONS, module.ICONS ?? {});

// An unknown name warns and draws nothing, rather than taking a frame down.
export function icon(name) {
  const Glyph = ICONS[name];
  if (!Glyph) {
    console.warn(`icons.jsx: no glyph named "${name}"`);
    return null;
  }
  return <Glyph />;
}
