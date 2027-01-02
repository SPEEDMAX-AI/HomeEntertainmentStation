import { FocusRing } from '../FocusRing.jsx';
import { ThumbTile } from './ThumbTile.jsx';

// MusicCard - one tile in the music rows on 31. Same anatomy as the shared
// Card (article.card, optional .tile wrapper, brackets + pill, art box, title,
// sub) but its artwork is a ThumbTile, because Card's art is a plain covering
// <img> and a music sleeve on this frame is a tile crop of a wallpaper sheet.
// Card is a frozen shared file, so the crop variant lives here instead.
//
// The .tile wrapper follows the frame exactly: the focused album card and every
// artist card wrap their art, and the unfocused album cards (2-5) do not - so
// `tile: true` keeps the wrapper on a card that takes no focus.
//
// Props
//   art         asset path tail (assets.js)
//   sheetTile   column 0-5 of the wallpaper sheet (ThumbTile)
//   artVariant  extra art class: 'artist' is the shorter 156 px box on 31
//   title, sub  the two lines under the art box
//   tile        true: keep the .tile wrapper when no focus needs it
//   focus       { id, flag } on the focused card (API.md A1)

export function MusicCard({ art, sheetTile, artVariant, title, sub, tile, focus }) {
  const artBox = (
    <div className={artVariant ? `art ${artVariant}` : 'art'}>
      <ThumbTile art={art} sheetTile={sheetTile} />
    </div>
  );

  return (
    <article className={focus ? 'card focus' : 'card'} data-focus-id={focus?.id}>
      {focus || tile ? (
        <div className="tile">
          {focus ? <FocusRing size="lg" /> : null}
          {focus?.flag ? <span className="flag">{focus.flag}</span> : null}
          {artBox}
        </div>
      ) : artBox}
      <div className="title">{title}</div>
      {sub ? <div className="sub">{sub}</div> : null}
    </article>
  );
}
