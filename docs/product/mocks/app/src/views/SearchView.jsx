import { Frame } from '../components/Frame.jsx';
import { Screen } from '../components/Screen.jsx';
import { TopBar } from '../components/TopBar.jsx';
import { Row } from '../components/Row.jsx';
import { QueryBox } from '../components/search/QueryBox.jsx';
import { KeyGrid } from '../components/search/KeyGrid.jsx';

// SearchView - the `search` view (API.md §3): the top bar with Search open, the
// query box, and then either the result row (11-search) or the alphabet grid
// (11-search-keyboard).
//
// It reads a fixture's `screen`:
//   topBar   TopBar props; Search is the open entry, so `search: { active: true }`
//   query    QueryBox props - `text`, and `caret` while focus is in the field
//   row      the one result row (Row props) - films and games share the list
//   keyGrid  KeyGrid props - the focused key, when the grid is up
//
// The frame draws one or the other, never both. Everything about how they look
// is mock.css (`.screen.search`, `.query-box`, `.kb`, `.key`) and the shared
// components; this file only says what the screen is made of.
export function SearchView({ frame }) {
  const { screen } = frame;
  return (
    <Frame caption={frame.caption}>
      <Screen variant="search">
        {screen.topBar ? <TopBar {...screen.topBar} /> : null}
        {screen.query ? <QueryBox {...screen.query} /> : null}
        {screen.row ? <Row {...screen.row} /> : null}
        {screen.keyGrid ? <KeyGrid {...screen.keyGrid} /> : null}
      </Screen>
    </Frame>
  );
}
