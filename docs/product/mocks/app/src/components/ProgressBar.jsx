// ProgressBar - the thin bar inside a card's art box.
//
// Props
//   value  0-100. Only the accent fill's inline width comes from here; the track,
//          the radius, the inset and the colour are mock.css `.prog` / `.dl`, and
//          the fill colour is the --progress-fill token (deferred defect B).
//   kind   'card' (default) - how far into a film or episode you are (.prog)
//          'download'       - a game download; mock.css gives it its own 42 % fill,
//                             so it takes no value (.dl)
//          'live'           - the now/next bar in a live channel row (live.css
//                             .lv-bar), same value as a card bar
//          'player' lands with 33: the player bar is a different control.
export function ProgressBar({ value, kind = 'card' }) {
  if (kind === 'download') return <span className="dl"><i /></span>;
  const className = kind === 'live' ? 'lv-bar' : 'prog';
  return <span className={className}><i style={{ width: `${value}%` }} /></span>;
}
