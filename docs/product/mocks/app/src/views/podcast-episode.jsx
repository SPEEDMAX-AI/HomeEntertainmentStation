import { Frame } from '../components/Frame.jsx';
import { Screen } from '../components/Screen.jsx';
import { TopBar } from '../components/TopBar.jsx';
import { Cover } from '../components/media/Cover.jsx';
import { ControlButton } from '../components/media/ControlButton.jsx';
import { EpisodeProgress } from '../components/podcast/EpisodeProgress.jsx';

// podcast-episode - the `podcast-episode` view (frame 56, v0.2 · 56 Podcast
// episode): an episode playing, drawn as 32-now-playing is, so the two pages
// read as the same player.
//
// It reuses 32's parts rather than copying them: the 440 px cover box
// (media/Cover.jsx, here holding the show's art), the round transport
// (media/ControlButton.jsx, previous / pause / next by episode), and
// media-playback.css `.np`, `.np-body`, `.np-artist`, `.np-progress`,
// `.np-controls`, `.ctl`, `.track`, `.val`, with mock.css `.caps` and
// `.page-title`.
//
// What it does NOT have is 32's queue panel: a podcast episode has no track
// list, so there is no `.np-queue` beside the body and the body runs the full
// width. That is also why the progress row carries what is left of the episode
// (podcast/EpisodeProgress.jsx) instead of 32's total length.
//
// It reads a fixture's `screen`:
//   topBar   TopBar props
//   episode  { art, kicker, title, showLine, progress:
//              { elapsed, remaining, value }, controls: [{ id, size?, focus? }] }
//            - `art` is the show's 1:1 cover crop; 32's album sleeve is a tile
//            crop, so the cover box takes either (media/Cover.jsx)
//   `controls` ids are the three transport glyphs 32 uses ('previous', 'pause',
//   'next'); `size: 'lg'` is the 116 px button and `focus: { id, flag }` sits on
//   the button that draws the ring (API.md §8 A1, element-scoped for a control).
export default function PodcastEpisodeView({ frame }) {
  const { screen } = frame;
  const episode = screen.episode;

  return (
    <Frame caption={frame.caption}>
      <Screen variant={screen.variant}>
        {screen.topBar ? <TopBar {...screen.topBar} /> : null}
        <div className="np">
          <Cover art={episode.art} sheetTile={episode.sheetTile} />
          <div className="np-body">
            <div className="caps">{episode.kicker}</div>
            <h1 className="page-title">{episode.title}</h1>
            <div className="np-artist">{episode.showLine}</div>
            <EpisodeProgress {...episode.progress} />
            <div className="np-controls">
              {(episode.controls ?? []).map((control) => (
                <ControlButton key={control.id} {...control} />
              ))}
            </div>
          </div>
        </div>
      </Screen>
    </Frame>
  );
}
