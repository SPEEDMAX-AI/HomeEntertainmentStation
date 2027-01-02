import { FocusRing } from './FocusRing.jsx';

// ListItem - one full-width row in a list, the shape the settings pages, the
// content-source page and the quick menu all use.
//
// Props
//   variant   the row class, word for word as the frames write it:
//             'set-row' (default, a settings entry), 'folder' (a content
//             source), 'qm-row' (a quick-menu entry), 'picker' (a picker row)
//   label     the row's name
//   sub       the second line - the hub's state for that row
//   subError  true draws that second line in the error colour (.sub.err)
//   icon      a row icon element, e.g. the .row-ico svg
//   go        the trailing chevron text, '›'
//   flag      the light pill, e.g. 'Focus' or 'Focus · OK removes it'
//   focus     true: brackets and the pill you pass in `flag`
//   weak      true: the smaller half-strength brackets on a reachable-only row
//   idle      true: a row you can reach but not open (dimmer label)
//   standalone true: the more room an entry row alone under a hint takes
//   children  anything after the label - a switch, a Remove / Restore button
//
// The row's box, padding, radius and gap are mock.css, per variant.
export function ListItem({
  variant = 'set-row',
  label,
  sub,
  subError,
  icon,
  go,
  flag,
  focus,
  weak,
  idle,
  standalone,
  children,
}) {
  const className = [variant, focus && 'focus', weak && 'weak', idle && 'idle', standalone && 'standalone']
    .filter(Boolean)
    .join(' ');

  return (
    <div className={className}>
      {focus ? <FocusRing size={weak ? 'sm' : 'lg'} /> : null}
      {flag ? <span className="flag">{flag}</span> : null}
      {icon ?? null}
      {label || sub ? (
        <div>
          {label}
          {sub ? <div className={subError ? 'sub err' : 'sub'}>{sub}</div> : null}
        </div>
      ) : null}
      {go ? <span className="go">{go}</span> : null}
      {children}
    </div>
  );
}
