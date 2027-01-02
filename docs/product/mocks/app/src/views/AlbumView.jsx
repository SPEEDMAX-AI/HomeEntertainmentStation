import { Frame } from '../components/Frame.jsx';
import { Screen } from '../components/Screen.jsx';
import { TopBar } from '../components/TopBar.jsx';
import { AlbumTracks } from '../components/player/AlbumTracks.jsx';

// AlbumView - an album's track list on the launcher (frame 34): the standard
// top bar over the wallpaper and the album block under it (API.md §3 `album`).
//
// It reads a fixture's `screen`:
//   variant  extra `.screen` classes, 'music' on this frame (media-playback.css
//            `.screen.music`)
//   topBar   TopBar props
//   album    AlbumTracks props - caps, title, subtitle, cover, tracks

export default function AlbumView({ frame }) {
  const { screen } = frame;

  return (
    <Frame caption={frame.caption}>
      <Screen variant={screen.variant}>
        <TopBar {...screen.topBar} />
        <AlbumTracks {...screen.album} />
      </Screen>
    </Frame>
  );
}
