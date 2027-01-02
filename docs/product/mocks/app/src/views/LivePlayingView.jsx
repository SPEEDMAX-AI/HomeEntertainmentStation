import { Frame } from '../components/Frame.jsx';
import { Screen } from '../components/Screen.jsx';
import { LivePlayer } from '../components/live/LivePlayer.jsx';

// LivePlayingView - fullscreen live (53): one picture under the on-air mark and
// the hub's now / next strip, with no chrome and no control bar. Owned by batch l
// (API.md §9).
//
// It reads a fixture's `screen`:
//   variant  extra `.screen` classes (none on this frame)
//   picture, pill, channel, now, next  - LivePlayer props (see
//            components/live/LivePlayer.jsx)
//
// Everything about how it looks is live.css / mock.css.
export function LivePlayingView({ frame }) {
  const { screen } = frame;

  return (
    <Frame caption={frame.caption}>
      <Screen variant={screen.variant}>
        <LivePlayer
          picture={screen.picture}
          pill={screen.pill}
          channel={screen.channel}
          now={screen.now}
          next={screen.next}
        />
      </Screen>
    </Frame>
  );
}

export default LivePlayingView;
