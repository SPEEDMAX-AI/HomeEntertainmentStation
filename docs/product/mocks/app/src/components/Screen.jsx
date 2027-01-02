// Screen - the 1920x1080 canvas under the caption: the veiled wallpaper, on top
// of which the frame draws its top bar, rows, pages or dialogs.
//
// Props
//   variant   extra `.screen` classes, the same words the HTML frames use:
//             'bare' (a page with no top bar), 'dense', 'games', 'search',
//             'backdrop', 'lock-bg' - a string, or undefined for the plain one
//   dimmed    true: this screen is the launcher layer behind a dialog or a quick
//             menu, so the whole subtree dims. A boolean, never a number (API §8
//             A2); the dim itself is mock.css `--layer-dim`, so a fixture or a
//             view never carries the value - never a scrim div, never opacity
//   children  the frame body
//
// Padding, wallpaper and veil are mock.css `.screen`; the variants' geometry is
// mock.css / the v0.2 sheets.
export function Screen({ variant, dimmed, children }) {
  const className = ['screen', variant, dimmed && 'dimmed'].filter(Boolean).join(' ');
  return <div className={className}>{children}</div>;
}
