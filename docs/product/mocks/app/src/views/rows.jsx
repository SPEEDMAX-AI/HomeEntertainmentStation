import { EntryCard } from '../components/EntryCard.jsx';
import { Frame } from '../components/Frame.jsx';
import { Screen } from '../components/Screen.jsx';
import { TopBar } from '../components/TopBar.jsx';
import { Row } from '../components/Row.jsx';

// RowsView - a frame that is a top bar over N content rows: 01-home, and every
// other home / row frame that draws the same thing with different data (the
// offline home, the game states, the same-title frame, the retro row, ...).
//
// It reads a fixture's `screen`:
//   variant   extra `.screen` classes (see Screen.jsx)
//   topBar    TopBar props, or null for a frame with no top bar. The offline home
//             is the same bar with `net: { online: false }`
//   empty     EntryCard props, for the no-source home (12.0·3); `rows` is then []
//   rows      Row props (see Row.jsx), in order. `[]` draws no scroller, and a row
//             whose `cards` is empty is dropped (an empty row is hidden)
//
// Focus ids are the fixture's own and carry their row
// (continue-watching/dune-part-two): one item may sit in two rows, and focus
// stays on its own copy (02-same-title). The view never merges or renumbers them.
//
// A frame that needs a different shape (a dialog over a row, a settings page, a
// keypad) gets its own view; it does not bend this one.
export default function RowsView({ frame }) {
  const { screen } = frame;
  return (
    <Frame caption={frame.caption}>
      <Screen variant={screen.variant}>
        {screen.topBar ? <TopBar {...screen.topBar} /> : null}
        {screen.empty ? <EntryCard {...screen.empty} /> : null}
        {(screen.rows ?? []).map((row, index) => <Row key={row.id ?? row.title ?? index} {...row} />)}
      </Screen>
    </Frame>
  );
}
