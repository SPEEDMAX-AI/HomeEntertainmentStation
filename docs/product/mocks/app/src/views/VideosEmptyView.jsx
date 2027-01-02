import { Frame } from '../components/Frame.jsx';
import { Screen } from '../components/Screen.jsx';
import { TopBar } from '../components/TopBar.jsx';
import { RowHead } from '../components/RowHead.jsx';
import { EmptyPanel } from '../components/videosEmpty/EmptyPanel.jsx';

// VideosEmptyView - the Videos row with a folder connected but nothing in it
// (12.0 · 14): the same top bar and row head as the `rows` view, over the one
// centred empty panel instead of a card strip.
//
// It reads a fixture's `screen`:
//   variant   extra `.screen` classes - 'videos-empty' here; that class is what
//             media.css hangs the 1040 px panel and the 58 px sentence on
//   topBar    TopBar props (see TopBar.jsx)
//   row       { title, specTag } - the row head, see RowHead.jsx
//   panel     EmptyPanel props (see EmptyPanel.jsx)
//
// A row whose body is an empty state is not `Row`'s shape (its container is a
// card strip), so the row head and the panel are drawn here; both pieces are the
// shared RowHead and this family's EmptyPanel.
export function VideosEmptyView({ frame }) {
  const { screen } = frame;
  return (
    <Frame caption={frame.caption}>
      <Screen variant={screen.variant}>
        {screen.topBar ? <TopBar {...screen.topBar} /> : null}
        <section className="row">
          <RowHead title={screen.row.title} specTag={screen.row.specTag} />
          <EmptyPanel {...screen.panel} />
        </section>
      </Screen>
    </Frame>
  );
}
