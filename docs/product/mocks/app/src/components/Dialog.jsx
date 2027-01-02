import { FocusRing } from './FocusRing.jsx';
import { ErrorIcon } from './icons.jsx';
import { Poster } from './Poster.jsx';

// Dialog - the notice the frames draw over the dimmed launcher: cannot play,
// cannot switch input, the TV did not answer. A panel, an optional poster, one
// icon + text title, one sentence, one action.
//
// Props
//   poster   asset path tail of the cover beside the message (Poster.jsx)
//   title    the dialog's title, e.g. 'Can’t play this file'
//   message  the one sentence under it
//   error    true (default) draws the red circled ! - an error always carries
//            icon and text, never a colour alone
//   action   { label, flag, focus, kind } - the single action, e.g. Back.
//            `kind` is the design system's button (default 'btn-primary');
//            `focus` gives it the small brackets and the pill
//   children anything else between the message and the action
//
// The panel itself is the design system's `.t-panel`; size and placement are
// mock.css `.dialog`.
export function Dialog({ poster, title, message, error = true, action, children }) {
  return (
    <div className="dialog t-panel">
      <div className="dialog-row">
        {poster ? <Poster src={poster} /> : null}
        <div>
          <h1>
            {error ? <ErrorIcon /> : null}
            {title}
          </h1>
          {message ? <p>{message}</p> : null}
          {children}
          {action ? (
            <span className={['btn', action.kind ?? 'btn-primary', 'hit', action.focus && 'focus'].filter(Boolean).join(' ')}>
              {action.focus ? <FocusRing size="sm" /> : null}
              {action.label}
              {action.flag ? <span className="flag">{action.flag}</span> : null}
            </span>
          ) : null}
        </div>
      </div>
    </div>
  );
}
