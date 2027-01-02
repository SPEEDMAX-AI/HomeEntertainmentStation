// Screen - the 1920x1080 canvas under the caption: the veiled wallpaper, on top
// of which the frame draws its top bar, rows, pages or dialogs.
//
// Props
//   variant   extra `.screen` classes, the same words the HTML frames use:
//             'bare' (a page with no top bar), 'dense', 'games', 'search',
//             'backdrop', 'lock-bg' - a string, or undefined for the plain one
//   dim       the launcher layer behind a dialog or a quick menu: the whole
//             screen subtree dims with `filter: brightness(<dim>)`, so a panel's
//             backdrop-filter samples dimmed pixels. A fixture writes `0.42`
//             (API §2); never a scrim div, never opacity
//   children  the frame body
//
// Padding, wallpaper and veil are mock.css `.screen`; the variants' geometry is
// mock.css / the v0.2 sheets.
export function Screen({ variant, dim, children }) {
  return (
    <div className={variant ? `screen ${variant}` : 'screen'} style={dim ? { filter: `brightness(${dim})` } : undefined}>
      {children}
    </div>
  );
}
