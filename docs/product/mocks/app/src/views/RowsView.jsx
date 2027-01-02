import { Frame } from '../components/Frame.jsx';
import { Screen } from '../components/Screen.jsx';
import { TopBar } from '../components/TopBar.jsx';
import { Row } from '../components/Row.jsx';

// RowsView - a frame that is a top bar over N content rows: 01-home, and every
// other home / row frame that draws the same thing with different data (the
// offline home, the retro row, the live rows, the NAS library, ...).
//
// It reads a fixture's `screen`:
//   variant   extra `.screen` classes (see Screen.jsx)
//   topBar    TopBar props, or null for a frame with no top bar
//   rows      Row props (see Row.jsx), in order
//
// A frame that needs a different shape (a dialog over a row, a settings page, a
// keypad) gets its own view; it does not bend this one.
export function RowsView({ frame }) {
  const { screen } = frame;
  return (
    <Frame caption={frame.caption}>
      <Screen variant={screen.variant}>
        {screen.topBar ? <TopBar {...screen.topBar} /> : null}
        {(screen.rows ?? []).map((row, index) => <Row key={row.title ?? index} {...row} />)}
      </Screen>
    </Frame>
  );
}
