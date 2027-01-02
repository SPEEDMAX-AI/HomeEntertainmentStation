import { FocusRing } from '../FocusRing.jsx';
import { PlayedGlyph } from './icons.jsx';

// EpisodeRow - one episode in an episode list: the show page's episode group on
// 55 and the season list on 58. It is the detail page's `.ep` row (media.css, as
// 21 draws an episode) with the two things those pages need that 21's four-row
// list has no room for: a `date` or an `index` code in the index column, and the
// watched/played state.
//
// Props (all data, no sizes)
//   index     what the fixed `.ep-idx` column holds: a series' 'S02E01', or the
//             date a podcast episode is listed by ('14 Mar')
//   title     the episode name
//   duration  the running time, e.g. '48 min' (.ep-dur)
//   progress  0-100, present only for the episode that was left part-way: the
//             thin accent bar under the title (.ep-bar, as on 21)
//   played    true: the episode has been played or watched through - the title
//             goes --ink-2 and the row ends in the check (podcast.css
//             `.pod-ep.played`). One "finished" state, one field, for both kinds
//             (API.md option A: PodcastEpisode and a series episode are both an
//             episode)
//   focus     { id, flag } - this row is the focus stop (58; API.md §8 A1): the
//             brackets wrap the row and the pill sits at its right end
//
// The state column is 24 px wide whether or not the mark is drawn, so an
// unplayed row is the same shape as a played one and the times line up.
export function EpisodeRow({ index, title, duration, progress, played, focus }) {
  return (
    <article
      className={['ep', 'pod-ep', played && 'played', focus && 'focus'].filter(Boolean).join(' ')}
      data-focus-id={focus?.id}
    >
      {focus ? <FocusRing size="lg" /> : null}
      {focus?.flag ? <span className="flag">{focus.flag}</span> : null}
      <span className="ep-idx">{index}</span>
      <div className="ep-body">
        <div className="ep-title">{title}</div>
        {progress != null ? <div className="ep-bar"><i style={{ width: `${progress}%` }} /></div> : null}
      </div>
      {duration ? <span className="ep-dur">{duration}</span> : null}
      <span className="ep-state">{played ? <PlayedGlyph /> : null}</span>
    </article>
  );
}
