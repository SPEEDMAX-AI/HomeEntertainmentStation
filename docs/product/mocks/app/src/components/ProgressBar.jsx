// ProgressBar - the thin bar inside a card's art box.
//
// Props
//   value  0-100. Only the accent fill's inline width comes from here; the track,
//          the radius, the inset and the colour are mock.css `.prog` / `.dl`, and
//          the fill colour is the --progress-fill token (deferred defect B).
//   kind   'card' (default) - how far into a film or episode you are (.prog)
//          'download'       - a game download; mock.css gives it its own 42 % fill,
//                             so it takes no value (.dl)
//          'live' / 'player' land with their frames (pass 3): the live bar and the
//          player bar are not the card bar and their markup is not here yet.
export function ProgressBar({ value, kind = 'card' }) {
  if (kind === 'download') return <span className="dl"><i /></span>;
  return <span className="prog"><i style={{ width: `${value}%` }} /></span>;
}
