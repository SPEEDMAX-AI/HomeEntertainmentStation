// EpisodeRow - one episode in the detail page's list (`.ep`).
//
// Props
//   index     the season/episode label, e.g. 'S01E03' (fixed 74 px column)
//   title     the episode name
//   duration  e.g. '76 min'
//   progress  0-100, present only for the episode that was left part-watched ->
//             the thin bar under the title (`.ep-bar`)
//
// The rows are focusable in the spec; frame 21 puts its one focus ring on the
// primary action, so the fixture carries no focus here. Box and type are
// media.css `.ep` / `.ep-idx` / `.ep-title` / `.ep-dur` / `.ep-bar`.
export function EpisodeRow({ index, title, duration, progress }) {
  return (
    <article className="ep">
      <span className="ep-idx">{index}</span>
      <div className="ep-body">
        <div className="ep-title">{title}</div>
        {progress != null ? <div className="ep-bar"><i style={{ width: `${progress}%` }} /></div> : null}
      </div>
      {duration ? <span className="ep-dur">{duration}</span> : null}
    </article>
  );
}
