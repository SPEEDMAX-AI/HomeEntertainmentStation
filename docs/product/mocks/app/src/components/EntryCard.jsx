import { FocusRing } from './FocusRing.jsx';

// EntryCard - the empty-home entry (12.0·3): the one panel a box with no content
// source shows, centred in the empty state area. One action, so one focus and no
// second button.
//
// Props
//   title  the entry's name, e.g. 'Add content'
//   body   the hub's slot sentence under it, e.g. 'No movie folder is connected yet.'
//   hint   the on-screen OK hint, e.g. 'Press OK to open Settings › Content sources.'
//          The hint is drawn on screen, not only in the caption strip
//   focus  { id, flag } - see Card.jsx; a still frame draws it focused
//   weak   true: the smaller half-strength brackets
//
// The panel is the design system's `.t-panel`; size, the 64 px title and the 32 px
// body are mock.css `.empty` / `.entry`.
export function EntryCard({ title, body, hint, focus, weak }) {
  const className = ['entry', 't-panel', focus && 'focus', weak && 'weak'].filter(Boolean).join(' ');
  return (
    <div className="empty">
      <div className={className} data-focus-id={focus?.id}>
        {focus ? <FocusRing size={weak ? 'sm' : 'lg'} /> : null}
        {focus?.flag ? <span className="flag">{focus.flag}</span> : null}
        <h1>{title}</h1>
        {body ? <p>{body}</p> : null}
        {hint ? <p className="hint">{hint}</p> : null}
      </div>
    </div>
  );
}
