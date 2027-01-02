import { Card } from './Card.jsx';
import { RowHead } from './RowHead.jsx';

// Row - one content row: the section, its RowHead, and the strip of cards
// under it.
//
// Props
//   title, meta, stale, specTag   handed to RowHead (see RowHead.jsx)
//   cards      Card props, one entry per card (see Card.jsx); the card objects
//              are spread into <Card>, so a card may also carry `id` as its key
//   container  the strip's class: 'scroller' (default) - the frames also use
//              'wall' for the poster wall; that sheet owns its geometry
//   children   instead of `cards`, any other row body
//
// A row with no cards draws nothing: the frames hide an empty row rather than
// leaving a heading over a gap (12.0·3).
//
// The vertical rhythm of a row - the head's gap to the strip, the strip's
// padding and its 40 px card gap - is mock.css `.scroller` / `.screen.dense`,
// so a row-spacing change is one CSS edit for every row on every frame.
export function Row({ title, meta, stale, specTag, container = 'scroller', cards, children }) {
  if (!children && Array.isArray(cards) && cards.length === 0) return null;

  return (
    <section className="row">
      <RowHead title={title} meta={meta} stale={stale} specTag={specTag} />
      <div className={container}>
        {cards
          ? cards.map((card, index) => <Card key={card.focus?.id ?? card.id ?? `${title}-${index}`} {...card} />)
          : children}
      </div>
    </section>
  );
}
