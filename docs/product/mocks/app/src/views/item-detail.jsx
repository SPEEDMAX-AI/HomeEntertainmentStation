import { Fragment } from 'react';
import { Frame } from '../components/Frame.jsx';
import { Screen } from '../components/Screen.jsx';
import { TopBar } from '../components/TopBar.jsx';
import { RowHead } from '../components/RowHead.jsx';
import { Poster } from '../components/Poster.jsx';
import { ActionButton } from '../components/detail/ActionButton.jsx';
import { Chip } from '../components/detail/Chip.jsx';
import { EpisodeRow } from '../components/detail/EpisodeRow.jsx';
import { Rail } from '../components/detail/Rail.jsx';

// DetailView - the `item-detail` view (frame 21, v0.2 · 12.0 · 13 Item detail):
// a top bar over the veiled item art, then the three-column detail - poster,
// hero (title, meta, synopsis, the one primary action, the season picker, the
// episode list) and the read-only Versions rail.
//
// It reads a fixture's `screen`:
//   variant   extra `.screen` classes - 'backdrop' for this frame
//   backdrop  asset tail of the veiled backdrop (Screen resolves it; the veil
//             is media.css `.screen.backdrop`)
//   topBar    TopBar props
//   poster    Poster props (`src`, `alt`) drawn with its `detail` variant
//   title, meta[], overview   the hero text; `meta` is joined with ` · `
//   action    ActionButton props (`label`, `focus: { id, flag }`)
//   seasons   Chip props (`label`, `active`)
//   episodes  { head: RowHead props, items: EpisodeRow props[] }
//   rail      Rail props (`heading`, `specTag`, `blocks` - in on-screen order)
//
// The grid, the type scale and the rail are media.css `.detail` / `.rail`; this
// family ships no CSS of its own and names no colour, size or radius.
// Registered in `src/views/index.js` as `item-detail` (API.md §9).
export function DetailView({ frame }) {
  const { screen } = frame;
  const { episodes, rail, action } = screen;
  return (
    <Frame caption={frame.caption}>
      <Screen variant={screen.variant} backdrop={screen.backdrop}>
        {screen.topBar ? <TopBar {...screen.topBar} /> : null}
        <div className="detail">
          <Poster src={screen.poster.src} alt={screen.poster.alt} variant="detail" />
          <div className="detail-main">
            <h1 className="detail-title">{screen.title}</h1>
            <div className="detail-meta">{screen.meta.map((part, index) => (
              <Fragment key={part}>{index > 0 ? <span className="sep">·</span> : null}{part}</Fragment>
            ))}</div>
            <p className="detail-overview">{screen.overview}</p>
            <div className="actions">
              <ActionButton {...action} />
            </div>
            <div className="seasons">
              {(screen.seasons ?? []).map((season) => <Chip key={season.label} {...season} />)}
            </div>
            <section className="row">
              <div className="eps-head">
                <RowHead title={episodes.head.title} meta={episodes.head.meta} specTag={episodes.head.specTag} />
              </div>
              <div className="ep-list">
                {(episodes.items ?? []).map((episode, index) => (
                  <EpisodeRow key={episode.index ?? index} {...episode} />
                ))}
              </div>
            </section>
          </div>
          <Rail {...rail} />
        </div>
      </Screen>
    </Frame>
  );
}
