import { Frame } from '../components/Frame.jsx';
import { Screen } from '../components/Screen.jsx';
import { TopBar } from '../components/TopBar.jsx';
import { Row } from '../components/Row.jsx';
import { RowHead } from '../components/RowHead.jsx';
import { Card } from '../components/Card.jsx';
import { ShowCard } from '../components/podcast/ShowCard.jsx';

// podcast-shows - the `podcast-shows` view (frame 54, v0.2 · 54 Podcasts): the
// home screen with its Podcasts row.
//
// It reads a fixture's `screen`:
//   variant  extra `.screen` classes (none on 54)
//   topBar   TopBar props (see TopBar.jsx)
//   rows     the rows the home screen already has, drawn by the shared Row - 54
//            keeps Continue watching above the podcast row so the frame is the
//            home screen and not a page (as 71/80/90 do for their new row)
//   shows    { title, meta, specTag, cards } - the Podcasts row: RowHead props
//            plus a ShowCard per entry (podcast/ShowCard.jsx). Its last card is
//            the row's viewAll entry, which is a shared Card with `variant: 'va'`
//            whose art box is square like the covers it ends (`.art.sq`)
//
// Only the show row is this view's own: it draws ShowCards, which the shared
// Row cannot (Card's art is a plain 16:9 covering <img> and a show's is 1:1).
// The extra sheets are the fixture's: `live` for the viewAll box 50 ends its
// rows with, `media-playback` for the row head's review pill.
export default function PodcastShowsView({ frame }) {
  const { screen } = frame;
  const shows = screen.shows;

  return (
    <Frame caption={frame.caption}>
      <Screen variant={screen.variant}>
        {screen.topBar ? <TopBar {...screen.topBar} /> : null}
        {(screen.rows ?? []).map((row, index) => (
          <Row key={row.title ?? index} {...row} />
        ))}
        {shows ? (
          <section className="row">
            <RowHead title={shows.title} meta={shows.meta} specTag={shows.specTag} />
            <div className="scroller">
              {(shows.cards ?? []).map((card) =>
                card.variant === 'va' ? (
                  <Card key={card.title} {...card} artVariant="sq va-art" />
                ) : (
                  <ShowCard key={card.id} {...card} />
                ),
              )}
            </div>
          </section>
        ) : null}
      </Screen>
    </Frame>
  );
}
