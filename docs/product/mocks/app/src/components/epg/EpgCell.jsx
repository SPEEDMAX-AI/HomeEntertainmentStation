import { FocusRing } from '../FocusRing.jsx';
import { ProgressBar } from '../ProgressBar.jsx';

// EpgCell - one programme of the guide grid: the title, the range the hub gave it
// and, on the programme that is on now, the same progress bar the channel list
// draws. `span` slots wide in the row's own grid.
//
// Props
//   title      the programme name
//   timeRange  'HH:MM–HH:MM', the hub's own strings
//   span       how many half-hour slots it runs (this cell's grid width)
//   progress   0-100 for the programme on now; omit for any other one
//   focus      { id, flag } - the focused programme: brackets around the cell and
//              the light pill whose text is `flag`, e.g. 'Focus · OK plays'.
//              The id is row-scoped: guide/<channel>/<programme>
//   noEpg      the channel has no programme info: the cell spans the whole window
//              and its words take the quiet tone (the same `no-epg` spelling the
//              live family uses for the channel card and row that has none, and
//              never a bare `empty` - mock.css owns `.empty` for the empty state)
//
// The pill sits above the cell (epg.css `.epg-cell .flag`), as it does on the
// channel rows of 51, so it never covers the title; the brackets, the box and the
// type are epg.css / mock.css, and the bar is the shared ProgressBar `kind: 'live'`
// (live.css `.lv-bar`, its fill the --progress-fill token).
export function EpgCell({ title, timeRange, span, progress, focus, noEpg }) {
  const className = ['epg-cell', noEpg && 'no-epg', focus && 'focus'].filter(Boolean).join(' ');

  return (
    <div className={className} style={{ gridColumn: `span ${span}` }} data-focus-id={focus?.id}>
      {focus ? <FocusRing size="lg" /> : null}
      {focus?.flag ? <span className="flag">{focus.flag}</span> : null}
      <div className="t">{title}</div>
      {timeRange ? <div className="at">{timeRange}</div> : null}
      {progress != null ? <ProgressBar kind="live" value={progress} /> : null}
    </div>
  );
}
