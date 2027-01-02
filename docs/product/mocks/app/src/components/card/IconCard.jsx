import { FocusRing } from '../FocusRing.jsx';
import { ProgressBar } from '../ProgressBar.jsx';
import { Card } from '../Card.jsx';
import { cardGlyph } from './icons.jsx';

// IconCard - the row card whose art box holds a glyph instead of a poster: a
// live channel (tv + number), a smart-home scene or device, the viewAll tile,
// and an input or folder entry. Card.jsx stays the poster card it was; this is
// the icon-art variant the frames draw (API.md §4), kept beside Card instead of
// inside it.
//
// Props - Card's data contract, plus:
//   icon       glyph name from ./icons.jsx: 'tv', 'scene', 'home', 'light',
//              'thermostat', 'fan', 'cover', 'switch', 'hdmi-port' (or 'port'),
//              'folder', 'file'. A `variant: 'va'` card takes the chevron by
//              itself (the frames pass no icon for it).
//   number     live channel number, top-left in the art box (.lv-num)
//   sub, kind  the lines under the title
//   noEpg      true: the hub sent no programme - no progress bar, and .no-epg
//              dims the second line (live.css)
//   dim        'offline' | 'unavailable' - the hub's readback, .card.offline /
//              .card.unavail (smart-home.css dims the glyph and the second line)
//   progress   0-100 progress bar inside the art box
//   state, stateAt, title, inert, focus { id, flag }, brackets, weak
//   variant    the card's frame class words: 'lv', 'va', 'sh-dev', or a
//              multi-word string the sheet needs
//
// No asset path is accepted here: an icon card never carries a poster, so it
// never calls asset() (which throws for a missing path - frames 52/81 rendered
// blank because of it).
//
// As on Card: `.tile` hugs the art box so the focus brackets wrap the tile and
// the title stays outside the corners, and the flag pill comes from focus.flag.
// Every icon card in the frames draws `.tile`, so it is always there.
const DIM_CLASS = { offline: 'offline', unavailable: 'unavail' };

function glyphName({ icon, variant }) {
  if (icon) return icon;
  const words = String(variant ?? '').split(/\s+/);
  return words.includes('va') ? 'chevron-right' : null;
}

export function IconCard({
  icon,
  number,
  title,
  sub,
  kind,
  progress,
  noEpg,
  dim,
  state,
  stateAt,
  focus,
  brackets,
  weak,
  inert,
  variant,
}) {
  const { Glyph, art, glyphClass } = cardGlyph(glyphName({ icon, variant }));
  const ring = Boolean(focus) || brackets;
  const className = [
    'card',
    variant,
    inert && 'inert',
    dim && DIM_CLASS[dim],
    noEpg && 'no-epg',
    focus && 'focus',
    weak && 'weak',
  ]
    .filter(Boolean)
    .join(' ');

  return (
    <article className={className} data-focus-id={focus?.id}>
      <div className="tile">
        {ring ? <FocusRing size={weak ? 'sm' : 'lg'} /> : null}
        {focus?.flag ? <span className="flag">{focus.flag}</span> : null}
        <div className={`art ${art}`}>
          {number != null ? <span className="lv-num">{number}</span> : null}
          <Glyph className={glyphClass} />
          {!noEpg && progress != null ? <ProgressBar value={progress} /> : null}
          {state ? (
            <span className={stateAt === 'right' ? 'state right' : 'state'}>{state}</span>
          ) : null}
        </div>
      </div>
      {title ? <div className="title">{title}</div> : null}
      {sub ? <div className="sub">{sub}</div> : null}
      {kind ? <div className="kind">{kind}</div> : null}
    </article>
  );
}

// CardOrIcon - one content-row entry: the poster Card, or IconCard when the
// entry names a glyph (or is the viewAll tile, which has no poster and no icon
// of its own). Row.jsx spreads a fixture's card objects straight into this, so
// a row mixes poster cards and icon cards with no per-card markup.
export function CardOrIcon(props) {
  return glyphName(props) ? <IconCard {...props} /> : <Card {...props} />;
}
