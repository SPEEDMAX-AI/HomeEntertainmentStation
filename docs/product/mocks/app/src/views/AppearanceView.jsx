import { Frame } from '../components/Frame.jsx';
import { Screen } from '../components/Screen.jsx';
import { ChoiceGroup } from '../components/appearance/ChoiceGroup.jsx';
import { PreviewPanel } from '../components/appearance/PreviewPanel.jsx';
import { Button } from '../components/appearance/Button.jsx';

// AppearanceView - 08-appearance, the only frame in the set that is this shape:
// a settings page with no top bar, laid out in two columns as `.layout` - the
// settings panel on the left (page head, three swatch groups, one action) and
// the preview panel on the right.
//
// It reads a fixture's `screen`:
//   variant  'bare' - a settings page carries no top bar, so it starts higher
//   topBar   null, as on every bare screen
//   heading  { kicker, title } - the .caps line and the h1.page-title
//   items    the groups, see ChoiceGroup.jsx
//   preview  see PreviewPanel.jsx
//   action   { label } - see Button.jsx
//
// `.layout` (1fr + a 470 px column, 30 px apart) and `.settings-panel` are
// mock.css; so is every rule the page draws with, which is why this family
// ships no stylesheet of its own.
//
// The page head is PageHead's job (API.md §4, landed by the stage-0 writer).
// Until it exists those two lines are the same two elements under mock.css's
// own `.caps` / `.page-title` rules; swap in <PageHead {...screen.heading} />
// when the writer lands it.
export function AppearanceView({ frame }) {
  const { screen } = frame;
  return (
    <Frame caption={frame.caption}>
      <Screen variant={screen.variant}>
        <div className="layout">
          <section className="settings-panel t-panel">
            <div className="caps">{screen.heading.kicker}</div>
            <h1 className="page-title">{screen.heading.title}</h1>
            {screen.items.map((group) => <ChoiceGroup key={group.id} {...group} />)}
            {screen.action ? <Button {...screen.action} /> : null}
          </section>
          <PreviewPanel {...screen.preview} />
        </div>
      </Screen>
    </Frame>
  );
}

export default AppearanceView;
