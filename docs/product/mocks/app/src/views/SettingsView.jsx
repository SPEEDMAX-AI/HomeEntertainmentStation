import { Frame } from '../components/Frame.jsx';
import { Screen } from '../components/Screen.jsx';
import { PageHead } from '../components/settings/PageHead.jsx';
import { Hint } from '../components/settings/Hint.jsx';
import { SetRow } from '../components/settings/SetRow.jsx';
import { SourceRow } from '../components/settings/SourceRow.jsx';
import { PickerRow } from '../components/settings/PickerRow.jsx';

// SettingsView - a settings page: the two lines of PageHead, then the row list,
// then an optional hint. It reads a fixture's `screen`:
//
//   variant   extra `.screen` classes (see Screen.jsx) - 'bare' for these pages
//   topBar    TopBar props, or null: a settings page carries no top bar
//   page      PageHead props: { kicker, title }
//   items     the rows, in order. A row is its component's props, and
//             `variant` picks the shape: 'set-row' (default), 'dev-row',
//             'folder' (a connected source), 'picker' (an Add folder candidate).
//             A group is one block inside the list:
//             { kind: 'group', title, items, hint } - its heading, its rows, its
//             own hint (07-movie-folders).
//   hint      the page's own hint: '…' or { text, variant: 'dev-hint' }
//
// Focus, the flag text, the bracket size and every anchor belong to the rows;
// the view never picks a focus and never sees a colour, size or radius.
//
export function SettingsView({ frame }) {
  const { screen } = frame;
  return (
    <Frame caption={frame.caption}>
      <Screen variant={screen.variant}>
        <PageHead {...screen.page} />
        {(screen.items ?? []).map((item, index) => (
          <Item key={itemKey(item, index)} item={item} />
        ))}
        {screen.emptyLine ? <p className="empty-line">{screen.emptyLine}</p> : null}
        {screen.hint ? <Hint {...hintProps(screen.hint)} /> : null}
      </Screen>
    </Frame>
  );
}

function Item({ item }) {
  if (item.kind === 'group') {
    return (
      <div className="group">
        <h3>{item.title}</h3>
        {(item.items ?? []).map((row, index) => (
          <Row key={itemKey(row, index)} row={row} />
        ))}
        {item.hint ? <Hint {...hintProps(item.hint)} /> : null}
      </div>
    );
  }
  return <Row row={item} />;
}

function Row({ row }) {
  if (row.variant === 'folder') return <SourceRow {...row} />;
  if (row.variant === 'picker') return <PickerRow {...row} />;
  return <SetRow {...row} />;
}

// A hint is a sentence or { text, variant } (API.md §8 A4).
function hintProps(hint) {
  return typeof hint === 'object' ? hint : { text: hint };
}

function itemKey(item, index) {
  return item.kind === 'group' ? `group-${item.title ?? index}` : item.label ?? index;
}
