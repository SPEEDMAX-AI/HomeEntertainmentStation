import { Fragment } from 'react';
import { Frame } from '../components/Frame.jsx';
import { Screen } from '../components/Screen.jsx';
import { TopBar } from '../components/TopBar.jsx';
import { RowHead } from '../components/RowHead.jsx';
import { ActionButton } from '../components/detail/ActionButton.jsx';
import { Chip } from '../components/detail/Chip.jsx';
import { EpisodeRow } from '../components/podcast/EpisodeRow.jsx';
import { asset } from '../assets.js';

// podcast-show - the `podcast-show` view (frame 55, v0.2 · 55 Podcast show): one
// show's page - 1:1 cover, title and byline line, description, the one primary
// action, the episode group's chips and its episodes.
//
// It is the item detail page (21) for a Podcast item (option A: kinds Podcast /
// PodcastEpisode), so it reuses that page's type and rows: `.detail-title`,
// `.detail-meta`, `.detail-overview`, `.actions`, `.seasons`, `.eps-head`,
// `.ep-list` are media.css and `ActionButton` / `Chip` are the detail family's.
// Two things differ, and both are the item, not a restyle: the cover is square
// (`.art.sq`, a 1:1 stand-in crop - the same cover the card on 54 carries) and
// there is no rail - a podcast has no versions to list.
//
// It reads a fixture's `screen`:
//   variant   extra `.screen` classes (none on 55: a show has no poster to
//             veil, so the page is the plain launcher screen, as 34 is)
//   topBar    TopBar props
//   artwork   the show cover: a 1:1 crop under assets/crops (assets.js)
//   title     the show name (.detail-title)
//   meta[]    the byline line, joined with ` · `: the author first, then the
//             kind, the episode count and the show's category
//   overview  the description
//   action    ActionButton props (`label`, `focus: { id, flag }`) - the screen's
//             one focus ring, as on 21
//   groups    the episode group's chips: { label, active } - the seasons-shaped
//             episode group, one chip per group (for a Podcast the group key is
//             the year, which is what the hub sends)
//   episodes  { head: RowHead props, items: EpisodeRow props[] }
//
// The grid, the chip row and the episode list are src/css/podcast.css `.pod`
// (`.pod`, `.pod-main`, `.pod-ep`); nothing here names a colour or a size.
export default function PodcastShowView({ frame }) {
  const { screen } = frame;
  const { episodes } = screen;

  return (
    <Frame caption={frame.caption}>
      <Screen variant={screen.variant}>
        {screen.topBar ? <TopBar {...screen.topBar} /> : null}
        <div className="pod">
          <div className="art sq">
            <img src={asset(screen.artwork)} alt="" />
          </div>
          <div className="pod-main">
            <h1 className="detail-title">{screen.title}</h1>
            <div className="detail-meta">
              {(screen.meta ?? []).map((part, index) => (
                <Fragment key={part}>{index > 0 ? <span className="sep">·</span> : null}{part}</Fragment>
              ))}
            </div>
            <p className="detail-overview">{screen.overview}</p>
            <div className="actions">
              <ActionButton {...screen.action} />
            </div>
            <div className="seasons">
              {(screen.groups ?? []).map((group) => <Chip key={group.label} {...group} />)}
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
        </div>
      </Screen>
    </Frame>
  );
}
