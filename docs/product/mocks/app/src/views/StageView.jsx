import { Frame } from '../components/Frame.jsx';
import { Screen } from '../components/Screen.jsx';
import { asset } from '../assets.js';

// StageView - the frame shape for fullscreen playback (12.0·5): one picture
// filling the canvas, no chrome, no persistent controls.
//
// It reads a fixture's `screen` (API.md §3, §8/A3, §9):
//   variant  extra `.screen` classes (none in 05-playback)
//   stage    the picture, an asset path tail resolved by assets.js
//
// `.stage` is inset into the screen and its image is object-fit cover
// (mock.css), so the picture fills the 1920x1080 canvas under the caption
// strip; the still is the artwork's own crop, never a black frame.
export function StageView({ frame }) {
  const { screen } = frame;
  return (
    <Frame caption={frame.caption}>
      <Screen variant={screen.variant}>
        <div className="stage">
          <img src={asset(screen.stage)} alt="" />
        </div>
      </Screen>
    </Frame>
  );
}

export default StageView;
