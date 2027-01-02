import { Frame } from '../components/Frame.jsx';
import { Screen } from '../components/Screen.jsx';
import { PageHead } from '../components/pinPage/PageHead.jsx';
import { PinDots } from '../components/pinPage/PinDots.jsx';
import { LockMessage } from '../components/pinPage/LockMessage.jsx';
import { PinKeypad } from '../components/pinPage/PinKeypad.jsx';
import { Hint } from '../components/pinPage/Hint.jsx';

// PinPageView - the two PIN entry pages (112 Set a PIN, 113 Type it again),
// owned by batch h (API.md §9). They are the settings page column - no top bar:
// the breadcrumb and page title, then the four dots, the message line, the
// pad and the hint, all inside `.lock-wrap` so lock.css aligns the column to
// `.page-title` instead of the centre it takes on the lock screen.
//
// It reads a fixture's `page` and `screen`:
//   page     PageHead props { kicker, title }
//   screen   variant            extra `.screen` classes, 'bare pin-page'
//            pin                { length, filled } - PinDots
//            message            { text, tone } - LockMessage
//            keypad             { container, keys } - PinKeypad (Keypad props)
//            hint               { text, variant } - Hint
//
// No new stylesheet: every rule these frames draw is already in mock.css
// (PageHead, .key, .flag), lock.css (dots, message, pad, hint, the pin-page
// column) and the design system's speed.css (brackets).
export function PinPageView({ frame }) {
  const { page, screen } = frame;
  return (
    <Frame caption={frame.caption}>
      <Screen variant={screen.variant}>
        <PageHead {...page} />
        <div className="lock-wrap">
          <PinDots length={screen.pin.length} filled={screen.pin.filled} />
          <LockMessage {...screen.message} />
          <PinKeypad {...screen.keypad} />
          <Hint {...screen.hint} />
        </div>
      </Screen>
    </Frame>
  );
}
