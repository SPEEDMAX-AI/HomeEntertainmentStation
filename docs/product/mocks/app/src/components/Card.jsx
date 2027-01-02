import { FocusRing } from './FocusRing.jsx';
import { ProgressBar } from './ProgressBar.jsx';
import { icon as glyph } from './icons.jsx';
import { asset } from '../assets.js';

// Card - one entry in a content row: the art box, the lines under it, and the
// focus brackets, spec pills and state badges the frames draw on top of it.
//
// Props (all optional except title; everything is data, no markup)
//   art        asset path tail from assets.js: 'artwork/dune-part-two.jpg',
//              'wallpapers/city.jpg'
//   icon       glyph name for an art box that draws an icon instead of artwork
//              (live TV: 'live-tv'; smart home: 'scene' | 'home' | 'light' |
//              'thermostat' | 'fan' | 'cover' | 'switch'): the frame's own SVG,
//              resolved through icons.jsx. A glyph carries its own class
//   number     the live channel number, drawn in the art box top-left (.lv-num)
//   artVariant extra art class, when the art box class is not implied by `icon`
//              or `variant`; the mapping is below
//   title      the line under the art box
//   sub, kind  the second line (.sub) and the Movie/Game label (.kind)
//   progress   0-100 progress bar on the art (.prog)
//   download   true draws the download bar (.dl)
//   play       true draws the play triangle (.play)
//   state      short reason badge inside the art box, e.g. 'Not installed'
//   stateAt    'right' pins that badge to the right (poster wall versions)
//   inertTag   pill in the tile's top-right, e.g. 'Reachable · OK does nothing'
//   same       the other top-right pill, e.g. 'Also in All'
//   noEpg      true: .no-epg - the live card whose channel has no programme info
//              (.prog is omitted by the fixture, the second line goes --ink-3)
//   dim        'offline' (.card.offline) or 'unavailable' (.card.unavail) - a
//              smart-home device the hub cannot reach. Note the sheet's class is
//              `unavail`, not `unavailable`
//   flag       the light pill in the tile's top-left, e.g. 'Focus'. It is the
//              focus flag: in the whole mock set its text is 'Focus' or
//              'Focus · OK does nothing', and it sits on the focused element only
//   focus      { id, flag } - this card is the focused one: large brackets and the
//              light pill whose text is `flag`. The id is row-scoped
//              (continue-watching/dune-part-two) and goes on the element as
//              data-focus-id, so one item in two rows keeps focus on its copy
//   brackets   true: draw brackets on a card that is not itself focused
//              (the frames that show the weak mark on every card)
//   weak       true: .weak - the brackets drop to the small half-strength size
//   inert, loading  the two dimmed card states (.card.inert / .card.loading)
//   tile       true: keep the .tile wrapper when no bracket, pill or flag needs it
//   variant    extra card class(es) for a v0.2 row: 'lv' (a live channel),
//              'va' (the viewAll tile), 'sh-dev' (a smart-home device),
//              'retro no-bios', ...
//
// The art box a card with no artwork draws, and the glyph that fills it, come
// from the family the row belongs to - the one mapping both sides must agree on:
//
//   live channel   variant 'lv'  + icon 'live-tv'  -> .art.lv-art  .lv-ico
//   viewAll tile   variant 'va'  + no icon         -> .art.va-art  .va-ico chevron
//   smart-home     icon 'scene' | 'home' | ...     -> .art.sh-art  .ico
//
// Two rules the frames keep everywhere, so this component keeps them too:
//   - `.flag` is the focus flag: in the whole mock set its text is 'Focus' or
//     'Focus · OK does nothing', and it sits on the focused element only. There
//     is therefore no separate flag slot - a pill comes from focus.flag.
//   - brackets, pills and flags live inside .tile, which hugs the art box, so
//     the title stays outside the corners.
export function Card({
  art,
  icon,
  number,
  artVariant,
  title,
  sub,
  kind,
  progress,
  download,
  play,
  state,
  stateAt,
  noEpg,
  dim,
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
  const isViewAll = /(^|\s)va(\s|$)/.test(variant ?? '');
  const artClass = artVariant ?? (isViewAll ? 'va-art' : icon === 'live-tv' ? 'lv-art' : icon ? 'sh-art' : null);
  const glyphName = icon ?? (isViewAll ? 'chevron-right' : null);

  const ring = Boolean(focus) || brackets;
  const wrapped = ring || focus?.flag || inertTag || same || tile || Boolean(glyphName);
  const className = [
    'card',
    variant,
    noEpg && 'no-epg',
    dim === 'offline' && 'offline',
    dim === 'unavailable' && 'unavail',
    inert && 'inert',
    loading && 'loading',
    focus && 'focus',
    weak && 'weak',
  ]
    .filter(Boolean)
    .join(' ');

  const artBox = (
    <div className={artClass ? `art ${artClass}` : 'art'}>
      {number != null ? <span className="lv-num">{number}</span> : null}
      {art ? <img src={asset(art)} alt="" /> : glyphName ? glyph(glyphName) : null}
      {progress != null ? <ProgressBar value={progress} /> : null}
      {download ? <ProgressBar kind="download" /> : null}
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
