import { Frame } from '../components/Frame.jsx';
import { Screen } from '../components/Screen.jsx';
import { TopBar } from '../components/TopBar.jsx';
import { RowHead } from '../components/RowHead.jsx';
import { MusicCard } from '../components/media/MusicCard.jsx';

// MusicView - 31-music: the top bar and two content rows, albums then artists.
// Each row keeps the frames' own anatomy (a row head and a `.scroller` strip);
// the cards are MusicCard, which is Card's anatomy with a ThumbTile for the
// sleeve crop. `.screen.music` (the variant) is what makes an album cover a
// 300 px square and an artist box the shorter 156 px one.
//
// It reads a fixture's `screen`:
//   variant  extra `.screen` classes ('music')
//   topBar   TopBar props (see TopBar.jsx)
//   rows     [{ title, meta, specTag, cards }] - RowHead props plus MusicCard
//            props per entry
//
// The extra sheet (`media-playback`) is linked per frame from the fixture's
// `sheets`.
export default function MusicView({ frame }) {
  const { screen } = frame;

  return (
    <Frame caption={frame.caption}>
      <Screen variant={screen.variant}>
        {screen.topBar ? <TopBar {...screen.topBar} /> : null}
        {(screen.rows ?? []).map((row) => (
          <section className="row" key={row.title}>
            <RowHead title={row.title} meta={row.meta} specTag={row.specTag} />
            <div className="scroller">
              {(row.cards ?? []).map((card) => (
                <MusicCard key={card.id} {...card} />
              ))}
            </div>
          </section>
        ))}
      </Screen>
    </Frame>
  );
}
