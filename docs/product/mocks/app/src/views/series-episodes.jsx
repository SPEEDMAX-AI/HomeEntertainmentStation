import { Fragment } from 'react';
import { Frame } from '../components/Frame.jsx';
import { Screen } from '../components/Screen.jsx';
import { TopBar } from '../components/TopBar.jsx';
import { PageTitle } from '../components/PageTitle.jsx';
import { RowHead } from '../components/RowHead.jsx';
import { Chip } from '../components/detail/Chip.jsx';
import { EpisodeRow } from '../components/podcast/EpisodeRow.jsx';

// series-episodes - the `series-episodes` view (frame 58, v0.2 · 58 Series
// episodes): one season of a series as a page of its own - the series name and
// byline, the season selector, and the season's episodes with their watched
// state.
//
// It is the episode half of the item detail page (21) without the poster, the
// synopsis, the primary action and the versions rail: on 21 the page carries
// four episode rows and no more, because the hero above them and the caption
// strip below leave no taller a list. This page is where the longer list goes,
// so it keeps 21's parts rather than inventing new ones - `.page-title` and
// `.detail-meta` for the head, the detail family's `Chip` for the season
// selector (`.seasons`), `RowHead` over the list (`.eps-head`) and media.css
// `.ep` rows (`.ep-list`) drawn by podcast/EpisodeRow.jsx, the row 55 uses for a
// podcast's episode group, which is where the played mark comes from.
//
// It reads a fixture's `screen`:
//   variant   extra `.screen` classes (none on 58)
//   topBar    TopBar props (see TopBar.jsx)
//   page      PageTitle props - the series name
//   meta[]    the byline line, joined with ` · `, as 21 writes it
//   seasons   Chip props (`label`, `active`): the season selector, >1 season
//   episodes  { head: RowHead props, items: EpisodeRow props[] } - one season's
//             episodes. `played: true` is a watched episode (quiet title and the
//             check), `progress` the one left part-way, and the row that holds
//             the screen's focus ring carries `focus: { id, flag }` (API.md §8 A1)
export default function SeriesEpisodesView({ frame }) {
  const { screen } = frame;
  const { episodes } = screen;

  return (
    <Frame caption={frame.caption}>
      <Screen variant={screen.variant}>
        {screen.topBar ? <TopBar {...screen.topBar} /> : null}
        <PageTitle {...screen.page} />
        <div className="detail-meta">
          {(screen.meta ?? []).map((part, index) => (
            <Fragment key={part}>{index > 0 ? <span className="sep">·</span> : null}{part}</Fragment>
          ))}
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
      </Screen>
    </Frame>
  );
}
