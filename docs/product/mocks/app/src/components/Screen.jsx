// Screen - the 1920x1080 canvas under the caption: the veiled wallpaper, on top
// of which the frame draws its top bar, rows, pages or dialogs.
//
// Props
//   variant   extra `.screen` classes, the same words the HTML frames use:
//             'bare' (a page with no top bar), 'dense', 'games', 'search',
//             'backdrop', 'lock-bg' - a string, or undefined for the plain one
//   children  the frame body
//
// Padding, wallpaper and veil are mock.css `.screen`; the variants' geometry is
// mock.css / the v0.2 sheets.
export function Screen({ variant, children }) {
  return <div className={variant ? `screen ${variant}` : 'screen'}>{children}</div>;
}
