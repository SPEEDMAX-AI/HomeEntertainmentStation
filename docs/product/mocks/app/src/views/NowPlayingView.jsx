import { Frame } from '../components/Frame.jsx';
import { Screen } from '../components/Screen.jsx';
import { TopBar } from '../components/TopBar.jsx';
import { Cover } from '../components/media/Cover.jsx';
import { ControlButton } from '../components/media/ControlButton.jsx';
import { TrackProgress } from '../components/media/TrackProgress.jsx';
import { QueueRow } from '../components/media/QueueRow.jsx';

// NowPlayingView - 32-now-playing: music's own page, and still a launcher page
// (same top bar, plain .screen). One `.np` flex row: the 440 px cover, the body
// (caps + page title + artist line + progress row + three round controls) and
// the 470 px glass queue panel.
//
// It reads a fixture's `screen`:
//   topBar      TopBar props (see TopBar.jsx)
//   nowPlaying  { art, sheetTile, kicker, title, artistLine, progress:
//                 { elapsed, duration, value }, controls: [{ id, size?,
//                 focus? }], queue: { kicker, title, rows: [{ id, title,
//                 duration }] } }
//
// The extra sheet (`media-playback`) is linked per frame from the fixture's
// `sheets`; `.np`, `.np-cover`, `.np-progress`, `.ctl`, `.np-queue` and
// `.q-row` all live in it.
export default function NowPlayingView({ frame }) {
  const { screen } = frame;
  const np = screen.nowPlaying;

  return (
    <Frame caption={frame.caption}>
      <Screen variant={screen.variant}>
        {screen.topBar ? <TopBar {...screen.topBar} /> : null}
        <div className="np">
          <Cover art={np.art} sheetTile={np.sheetTile} />
          <div className="np-body">
            <div className="caps">{np.kicker}</div>
            <h1 className="page-title">{np.title}</h1>
            <div className="np-artist">{np.artistLine}</div>
            <TrackProgress {...np.progress} />
            <div className="np-controls">
              {(np.controls ?? []).map((control) => (
                <ControlButton key={control.id} {...control} />
              ))}
            </div>
          </div>
          <aside className="np-queue t-panel">
            <div className="caps">{np.queue.kicker}</div>
            <h3>{np.queue.title}</h3>
            {(np.queue.rows ?? []).map((row) => (
              <QueueRow key={row.id} {...row} />
            ))}
          </aside>
        </div>
      </Screen>
    </Frame>
  );
}
