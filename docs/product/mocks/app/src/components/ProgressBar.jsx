// ProgressBar - the thin bar inside a card's art box.
//
// Props
//   value  0-100. Only the accent fill's inline width comes from here; the track,
//          the radius, the inset and the colour are mock.css `.prog` / `.dl`.
//   kind   'prog' (default) - how far into a film or episode you are (.prog)
//          'dl'             - a game download; mock.css gives it its own 42 % fill,
//                             so it takes no value (.dl)
export function ProgressBar({ value, kind = 'prog' }) {
  if (kind === 'dl') return <span className="dl"><i /></span>;
  return <span className="prog"><i style={{ width: `${value}%` }} /></span>;
}
