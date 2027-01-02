import { FocusRing } from '../FocusRing.jsx';
import { ProgressBar } from '../ProgressBar.jsx';
import { asset } from '../../assets.js';

// ShowCard - one show in the Podcasts row on 54. Same anatomy as the shared Card
// and the album sleeve on 31 (article.card, the .tile wrapper, brackets + pill,
// art box, title, sub), but the cover is 1:1: the box is a square (.art.sq) and
// the picture is a 1:1 stand-in crop ('crops/1x1-*.jpg', assets/crops/
// make-crops.py). The repo has no podcast cover art, so the mock cuts one from
// a landscape source; Card's art is a plain covering <img> and Card is a shared
// file (API.md §9), so the show cover's box lives here - the same reason
// media/MusicCard.jsx exists.
//
// Props
//   art        the 1:1 cover crop (assets.js), e.g. 'crops/1x1-original-2.jpg'
//   title      the show's name
//   sub        '<author> · <n> episodes'
//   progress   0-100: how far through the show you are. Drawn by mock.css
//              `.prog` on the art box, the same bar as on a home card
//   focus      { id, flag } on the focused show (API.md §8 A1)
//
// The 1:1 box is src/css/podcast.css `.art.sq`; the title and sub are mock.css
// `.title` / `.sub`, identical to every other row.
export function ShowCard({ art, title, sub, progress, focus }) {
  const artBox = (
    <div className="art sq">
      <img src={asset(art)} alt="" />
      {progress != null ? <ProgressBar value={progress} /> : null}
    </div>
  );

  return (
    <article className={focus ? 'card focus' : 'card'} data-focus-id={focus?.id}>
      {focus ? (
        <div className="tile">
          <FocusRing size="lg" />
          {focus.flag ? <span className="flag">{focus.flag}</span> : null}
          {artBox}
        </div>
      ) : (
        artBox
      )}
      <div className="title">{title}</div>
      {sub ? <div className="sub">{sub}</div> : null}
    </article>
  );
}
