import { FocusRing } from './FocusRing.jsx';
import { ProgressBar } from './ProgressBar.jsx';
import { asset } from '../assets.js';

// Card - one entry in a content row: the art box, the lines under it, and the
// focus brackets, spec pills and state badges the frames draw on top of it.
//
// Props (all optional except title; everything is data, no markup)
//   art        asset path tail from assets.js: 'artwork/dune-part-two.jpg',
//              'wallpapers/city.jpg'
//   artVariant extra art class: 'poster' (poster wall), 'artist' (music), ...
//   title      the line under the art box
//   sub, kind  the second line (.sub) and the Movie/Game label (.kind)
//   progress   0-100 progress bar on the art (.prog)
//   download   true draws the download bar (.dl)
//   play       true draws the play triangle (.play)
//   state      short reason badge inside the art box, e.g. 'Not installed'
//   stateAt    'right' pins that badge to the right (poster wall versions)
//   inertTag   pill in the tile's top-right, e.g. 'Reachable · OK does nothing'
//   same       the other top-right pill, e.g. 'Also in All'
//   focus      { id, flag } - this card is the focused one: large brackets and the
//              light pill whose text is `flag` ('Focus', 'Focus · OK does nothing').
//              `id` is the focus id the walkthrough follows; it carries its row
//              (continue-watching/dune-part-two) because one item can sit in two
//              rows (02-same-title) and focus stays on its own copy
//   brackets   true: draw brackets on a card that is not itself focused
//              (the frames that show the weak mark on every card)
//   weak       true: .weak - the brackets drop to the small half-strength size
//   inert, loading  the two dimmed card states (.card.inert / .card.loading)
//   tile       true: keep the .tile wrapper when no bracket, pill or flag needs it
//   variant    extra card class for a v0.2 row: 'lv' (live), 'retro', ...
//
// Two rules the frames keep everywhere, so this component keeps them too:
//   - `.flag` is the focus flag: in the whole mock set its text is 'Focus' or
//     'Focus · OK does nothing', and it sits on the focused element only. There
//     is therefore no separate flag slot - a pill comes from focus.flag.
//   - brackets, pills and flags live inside .tile, which hugs the art box, so
//     the title stays outside the corners.
export function Card({
  art,
  artVariant,
  title,
  sub,
  kind,
  progress,
  download,
  play,
  state,
  stateAt,
  inertTag,
  same,
  focus,
  brackets,
  weak,
  inert,
  loading,
  tile,
  variant,
}) {
  const ring = Boolean(focus) || brackets;
  const wrapped = ring || inertTag || same || tile;
  const className = ['card', variant, inert && 'inert', loading && 'loading', focus && 'focus', weak && 'weak']
    .filter(Boolean)
    .join(' ');

  const artBox = (
    <div className={artVariant ? `art ${artVariant}` : 'art'}>
      <img src={asset(art)} alt="" />
      {progress != null ? <ProgressBar value={progress} /> : null}
      {download ? <ProgressBar kind="dl" /> : null}
      {play ? <span className="play" /> : null}
      {state ? <span className={stateAt === 'right' ? 'state right' : 'state'}>{state}</span> : null}
    </div>
  );

  return (
    <article className={className} data-focus-id={focus?.id}>
      {wrapped ? (
        <div className="tile">
          {ring ? <FocusRing size={weak ? 'sm' : 'lg'} /> : null}
          {focus?.flag ? <span className="flag">{focus.flag}</span> : null}
          {inertTag ? <span className="inert-tag">{inertTag}</span> : null}
          {same ? <span className="same">{same}</span> : null}
          {artBox}
        </div>
      ) : artBox}
      {title ? <div className="title">{title}</div> : null}
      {sub ? <div className="sub">{sub}</div> : null}
      {kind ? <div className="kind">{kind}</div> : null}
    </article>
  );
}
