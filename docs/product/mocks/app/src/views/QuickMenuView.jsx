import { Frame } from '../components/Frame.jsx';
import { Screen } from '../components/Screen.jsx';
import { Behind } from '../components/quickMenu/Behind.jsx';
import { QuickMenu } from '../components/quickMenu/QuickMenu.jsx';

// QuickMenuView - the frame shape for the quick menu opened over the launcher:
// 12.0·15 (the four-row list) and 15-quick-menu-confirm (one action's second
// ask). Menu / Start opens it in place; it is never a new screen.
//
// It reads a fixture's `screen` (API.md §3, §8/A3):
//   variant    extra `.screen` classes (none in 15 / 15-confirm)
//   behind     the launcher layer that stays behind: Behind props
//              (see components/quickMenu/Behind.jsx)
//   quickMenu  the panel: QuickMenu props (see components/quickMenu/QuickMenu.jsx)
//
// The launcher layer and the panel are siblings inside the one `.screen`, in
// that order, so the panel sits over the dimmed layer.
export function QuickMenuView({ frame }) {
  const { screen } = frame;
  return (
    <Frame caption={frame.caption}>
      <Screen variant={screen.variant}>
        <Behind {...screen.behind} />
        <QuickMenu {...screen.quickMenu} />
      </Screen>
    </Frame>
  );
}

export default QuickMenuView;
