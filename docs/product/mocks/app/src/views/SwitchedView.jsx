import { Frame } from '../components/Frame.jsx';
import { Screen } from '../components/Screen.jsx';
import { Switched } from '../components/files/Switched.jsx';

// SwitchedView - the static screen the box keeps after a successful input
// switch: a bare screen with one centred notice, no top bar, nothing focusable
// (82-input-switched).
//
// It reads a fixture's `screen`:
//   icon     glyph name in components/files/icons.jsx ('hdmi-port')
//   title    'Switched to PlayStation 5'
//   message  'Press Back to come home'
//
// The screen's own class - bare and centred - is `.screen.bare.in-switched` in
// v02.css, so the fixture carries no class names.
export function SwitchedView({ frame }) {
  const { screen } = frame;
  return (
    <Frame caption={frame.caption}>
      <Screen variant="bare in-switched">
        <Switched icon={screen.icon} title={screen.title} message={screen.message} />
      </Screen>
    </Frame>
  );
}
