import { Fragment } from 'react';
import { Frame } from '../components/Frame.jsx';
import { Screen } from '../components/Screen.jsx';
import { TopBar } from '../components/TopBar.jsx';
import { Poster } from '../components/Poster.jsx';
import { Rail } from '../components/detail/Rail.jsx';
import { Genres } from '../components/games/Genres.jsx';
import { StudioLine } from '../components/games/StudioLine.jsx';

// GameDetailView - the `game-detail` view (frame 62): a game page in the shape 21
// draws a series - the veiled hero art, the capsule beside the hero text, and the
// read-only rail.
//
// It reads a fixture's `screen`:
//   variant   extra `.screen` classes - 'backdrop' here (media.css owns the veil)
//   backdrop  asset tail of the veiled hero art; Screen resolves it
//   topBar    TopBar props
//   poster    Poster props (`src`, `alt`), drawn with its `detail` variant
//   title, meta[]   the hero text; `meta` is joined with ` · ` as on 21
//   studio    { developer, publisher } - its own line under the meta
//   overview  the description - one string like 21's, but a store description
//             runs to paragraphs: split on a blank line, so the fixture keeps the
//             one field and the frame draws one paragraph per block
//   genres    the genre chip row
//   rail      Rail props - read-only, and nothing on it is focusable
//
// There is deliberately no `.actions` block and no focus stop: this phase is
// display only, so the page draws no Play action (frame 21's one focus ring sits
// on its primary action; a game has none yet). The grid and the type scale are
// media.css `.detail`, the studio line and the genre row are this family's own
// (src/css/games.css), and the rail / chip are the detail family's components.
//
// Registered by file name: this file is the `game-detail` view (API.md §9).
export default function GameDetailView({ frame }) {
  const { screen } = frame;
  const { poster, studio, rail } = screen;
  // a store description runs to paragraphs; the fixture keeps them in one string
  const paragraphs = String(screen.overview ?? '').split(/\n\s*\n/).filter(Boolean);

  return (
    <Frame caption={frame.caption}>
      <Screen variant={screen.variant} backdrop={screen.backdrop}>
        {screen.topBar ? <TopBar {...screen.topBar} /> : null}
        <div className="detail">
          <Poster src={poster.src} alt={poster.alt} variant="detail" />
          <div className="detail-main">
            <h1 className="detail-title">{screen.title}</h1>
            <div className="detail-meta">
              {(screen.meta ?? []).map((part, index) => (
                <Fragment key={part}>{index > 0 ? <span className="sep">·</span> : null}{part}</Fragment>
              ))}
            </div>
            {studio ? <StudioLine {...studio} /> : null}
            <div className="game-overview">
              {paragraphs.map((paragraph, index) => (
                <p key={index} className="detail-overview">{paragraph}</p>
              ))}
            </div>
            <Genres genres={screen.genres} />
          </div>
          {rail ? <Rail {...rail} /> : null}
        </div>
      </Screen>
    </Frame>
  );
}
