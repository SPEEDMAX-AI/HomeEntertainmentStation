import { Frame } from '../components/Frame.jsx';
import { Screen } from '../components/Screen.jsx';
import { Keypad } from '../components/lock/Keypad.jsx';
import { LockHeader } from '../components/lock/LockHeader.jsx';
import { LockMessage } from '../components/lock/LockMessage.jsx';
import { PinDots } from '../components/lock/PinDots.jsx';

// LockView - the boot lock screen (100-103): no top bar, the heavy lock veil,
// and one centred column - STATION wordmark, clock, the PIN dots, one message
// line and the 3x4 PIN pad.
//
// It reads a fixture's `screen` (frozen names, API.md §9):
//   variant   'bare lock-bg' - Screen's extra classes
//   brand     the wordmark text, 'Station'
//   clock     'HH:MM', pinned by the fixture
//   pin       { length, filled }         - PinDots
//   message   { text, tone }             - LockMessage; tone 'info' | 'error'
//   keypad    { keys, weak, disabled }   - the family's numeric Keypad; a key's
//             focus is { id, flag } on the key (API.md §8 A1)
//
// Layout (.lock-wrap) and every type/colour/spacing value are lock.css on top
// of mock.css; nothing here decides one. The lock screen carries no shell:focus
// and no action plan - that is the frame's caption, not a prop.
export function LockView({ frame }) {
  const { screen } = frame;
  return (
    <Frame caption={frame.caption}>
      <Screen variant={screen.variant}>
        <div className="lock-wrap">
          <LockHeader brand={screen.brand} clock={screen.clock} />
          <PinDots {...screen.pin} />
          <LockMessage {...screen.message} />
          <Keypad {...screen.keypad} />
        </div>
      </Screen>
    </Frame>
  );
}
