import { Frame } from '../components/Frame.jsx';
import { Screen } from '../components/Screen.jsx';
import { PlayerBar } from '../components/player/PlayerBar.jsx';
import { TrackListOverlay } from '../components/player/TrackListOverlay.jsx';
import { asset } from '../assets.js';

// PlayerView - the full-bleed player frames (33, 35, 36): the still, the bottom
// scrim, the bar Up summons, and - when a pill is open - one track list laid
// over the bar. No top bar (API.md §3 `player`).
//
// It reads a fixture's `screen`:
//   still           asset tail of the full-bleed picture
//   title, episode  the bar's head line
//   elapsed, remaining, progress   the seek row
//   controls        ControlButton props (focus is data on the button)
//   pills, tracks   the two track capsules and the lists they open
//   openTrackList   null, or the key in `tracks` the overlay draws
//
// Layer order is the frames' own and load-bearing: still, shade, list, bar -
// the caption strip sits above all of it (mock.css). `.stage`, `.pl-shade`,
// `.pl-ui` and `.pl-list` are media-playback.css.
export default function PlayerView({ frame }) {
  const { screen } = frame;
  const openList = screen.openTrackList ? screen.tracks[screen.openTrackList] : null;

  return (
    <Frame caption={frame.caption}>
      <Screen variant={screen.variant}>
        <div className="stage">
          <img src={asset(screen.still)} alt="" />
        </div>
        <div className="pl-shade" />
        {openList ? <TrackListOverlay {...openList} /> : null}
        <PlayerBar
          title={screen.title}
          episode={screen.episode}
          elapsed={screen.elapsed}
          remaining={screen.remaining}
          progress={screen.progress}
          controls={screen.controls}
          pills={screen.pills}
          tracks={screen.tracks}
        />
      </Screen>
    </Frame>
  );
}
