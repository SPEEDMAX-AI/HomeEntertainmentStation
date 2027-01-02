import { TopBar } from '../TopBar.jsx';
import { Row } from '../Row.jsx';

// Behind - the launcher layer that stays on screen under the quick menu
// (12.0·15 and its confirm). Never a separate screen.
//
// It is the shared launcher components, read-only: the bar is `TopBar`, the
// rows are `Row`/`Card`, so a quick-menu frame draws the launcher the same way
// every other frame does. The layer dims as a whole - its own wallpaper, the
// bar and the cards - which is mock.css `.behind` (`filter: brightness(.42)`),
// so the fixture's `dimmed: true` states what the sheet does instead of
// carrying a number (API.md §8/A2).
//
// Props (a fixture's `screen.behind`)
//   dimmed  true: the layer sits behind an overlay and is dimmed whole. Nothing
//           in it is focusable, so no row and no card carries `focus`: behind a
//           panel no ring, no weak mark and no flag is drawn (API.md §2)
//   topBar  TopBar props (see TopBar.jsx)
//   rows    Row props (see Row.jsx), in order
//
// A behind layer that is not the rows home (API.md §8/A3: `settings` on 72,
// `files` on 92) belongs to its own family's view; this one is the home layer
// the two quick-menu frames sit on.
export function Behind({ dimmed = true, topBar, rows = [] }) {
  return (
    <div className="behind" data-dimmed={dimmed ? 'true' : 'false'}>
      {topBar ? <TopBar {...topBar} /> : null}
      {rows.map((row, index) => <Row key={row.id ?? row.title ?? index} {...row} />)}
    </div>
  );
}
