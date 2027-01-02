import { Card } from './Card.jsx';
import { RowHead } from './RowHead.jsx';

// Row - one content row: the section, its RowHead, and the strip of cards
// under it.
//
// Props
//   title, meta, stale, specTag   handed to RowHead (see RowHead.jsx)
//   cards      Card props, one entry per card (see Card.jsx); the card objects
//              are spread into <Card>, so a card may also carry `id` as its key
//   posters    the poster wall's tiles (20, `container: 'wall'`): each is
//              { src, title, badge, zoom, objectPosition, focus }, drawn as the
//              frames draw a wall tile - a Card whose art is the 2:3 poster, with
//              the version badge on the right and the placeholder sheet's crop
//   container  the strip's class: 'scroller' (default) | 'wall' | 'vlist' - the
//              sheets own their geometry
//   children   instead of `cards` / `posters`, any other row body
//
// A row with no cards draws nothing: the frames hide an empty row rather than
// leaving a heading over a gap (12.0·3).
//
// The vertical rhythm of a row - the head's gap to the strip, the strip's
// padding and its 40 px card gap - is mock.css `.scroller` / `.screen.dense`,
// so a row-spacing change is one CSS edit for every row on every frame.
export function Row({ title, meta, stale, specTag, container = 'scroller', cards, posters, children }) {
  if (!children && Array.isArray(cards) && cards.length === 0) return null;

  return (
    <section className="row">
      <RowHead title={title} meta={meta} stale={stale} specTag={specTag} />
      <div className={container}>
        {cards ? (
          cards.map((card, index) => <Card key={card.focus?.id ?? card.id ?? `${title}-${index}`} {...card} />)
        ) : posters ? (
          posters.map((poster, index) => (
            <Card key={poster.focus?.id ?? poster.src ?? `${title}-${index}`} {...wallTile(poster)} />
          ))
        ) : (
          children
        )}
      </div>
    </section>
  );
}

// A poster-wall tile is a Card: media.css `.wall .card` / `.wall .art.poster`
// owns the 2:3 box and the six-column grid, and the version badge sits right so
// it never meets the Focus pill.
function wallTile({ src, title, badge, zoom, objectPosition, focus }) {
  return {
    art: src,
    artVariant: zoom ? 'poster zoom' : 'poster',
    objectPosition,
    title,
    state: badge,
    stateAt: 'right',
    focus,
    tile: true,
  };
}
