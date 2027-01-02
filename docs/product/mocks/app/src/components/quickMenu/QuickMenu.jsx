import { FocusRing } from '../FocusRing.jsx';

// QuickMenu - the right-rail panel the Menu key / gamepad Start opens over the
// dimmed launcher (12.0·15): the four-row menu, or one action's second ask.
//
// The panel is the only focused thing on screen while it is up: the launcher
// behind it (`Behind.jsx`) draws no ring, no weak mark and no flag.
//
// Props (a fixture's `screen.quickMenu`)
//   kind     'list' - Settings, Sleep, Restart, Power off; 'confirm' - one
//            action's second ask (Cancel + the action). Both are drawn the same
//            way (`.quick-menu t-panel`, a `.caps` heading, one `.qm-row` per
//            row), so `kind` is data for the flow, not a class or a size
//   heading  the panel's caps line: 'Quick menu' or 'Restart?'
//   rows     [{ label, focus: { id, flag } }] - one `.qm-row` per entry, in
//            order. `focus` marks the focused row: `.qm-row.focus` carries the
//            row highlight and the small half-brackets (15 px arms, `FocusRing
//            size="sm"`), and its pill sits outside the row's right edge
//            (mock.css `.qm-row .flag`)
//
// Rail position, width, padding, row height and radius are mock.css
// `.quick-menu` / `.qm-row`; the panel surface is the design system `t-panel`.
export function QuickMenu({ kind, heading, rows = [] }) {
  return (
    <aside className="quick-menu t-panel" data-kind={kind}>
      <span className="caps">{heading}</span>
      {rows.map((row, index) => (
        <div
          key={row.label ?? index}
          className={row.focus ? 'qm-row focus' : 'qm-row'}
          data-focus-id={row.focus?.id}
        >
          {row.focus ? <FocusRing size="sm" /> : null}
          {row.label}
          {row.focus?.flag ? <span className="flag">{row.focus.flag}</span> : null}
        </div>
      ))}
    </aside>
  );
}
