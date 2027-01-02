import { EntryCard } from '../components/EntryCard.jsx';
import { Frame } from '../components/Frame.jsx';
import { Hint } from '../components/Hint.jsx';
import { PageTitle } from '../components/PageTitle.jsx';
import { Row } from '../components/Row.jsx';
import { Screen } from '../components/Screen.jsx';
import { TopBar } from '../components/TopBar.jsx';
import { WidgetStrip } from '../components/WidgetStrip.jsx';

// rows - a view that is a top bar over plugin widgets, a page head and content
// rows (API §8 A3): 01, 02, 04, 09, 10, 42, 50, 60, 71, 80, 90, 94 ...
//
// It reads a fixture's `screen`, in this order:
//   variant   extra `.screen` classes (see Screen.jsx)
//   dimmed    true: this screen is the layer behind an overlay (see Screen.jsx)
//   topBar    TopBar props, or null for a frame with no top bar. The offline home
//             is the same bar with `net: { online: false }`
//   page      { title, specTag, summary: { text, variant } } - a page heading above
//             the rows (42); `summary` is the line under it, styled by the sheet
//   empty     EntryCard props, for the no-source home (12.0·3); `rows` is then []
//   widgets   WidgetStrip props, one per plugin widget (09 - WIRE §8: one per row)
//   rows      Row props (see Row.jsx), in order. `[]` draws no scroller, and a row
//             whose `cards` is empty is dropped (an empty row is hidden). A row
//             names its own strip: `container: 'scroller' | 'wall' | 'vlist'`
//   hint      { text, variant } - the note under the rows (42, 80)
//
// Focus is data on the card that carries it (`focus: { id, flag }`, API §8 A1):
// the id is row-scoped, so one item sitting in two rows keeps focus on its own
// copy and the view never renumbers it.
//
// A frame that reads differently from this shape gets its own view file; it does
// not bend this one.
export default function RowsView({ frame }) {
  const { screen } = frame;
  const { summary, ...page } = screen.page ?? {};

  return (
    <Frame caption={frame.caption}>
      <Screen variant={screen.variant} dimmed={screen.dimmed}>
        {screen.topBar ? <TopBar {...screen.topBar} /> : null}
        {screen.page ? <PageTitle {...page} /> : null}
        {summary ? <p className={summary.variant}>{summary.text}</p> : null}
        {screen.empty ? <EntryCard {...screen.empty} /> : null}
        {(screen.widgets ?? []).map((widget, index) => <WidgetStrip key={widget.title ?? index} {...widget} />)}
        {(screen.rows ?? []).map((row, index) => <Row key={row.id ?? row.title ?? index} {...row} />)}
        {screen.hint ? <Hint {...screen.hint} /> : null}
      </Screen>
    </Frame>
  );
}
