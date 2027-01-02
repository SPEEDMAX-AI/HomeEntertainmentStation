import { FocusRing } from './FocusRing.jsx';
import { icon as glyph } from './icons.jsx';
import { Poster } from './Poster.jsx';

// Dialog - the notice the frames draw over the dimmed launcher: cannot play,
// cannot switch input, the TV did not answer, a file this box cannot preview.
// A panel, an optional cover, one icon + text title, one sentence, one action.
//
// Props
//   variant  'cover' (a 172x248 cover beside the message: 06, 52, 61, 72) or
//            'plain' (no cover, the message gets the .dlg-body column: 81, 92).
//            Defaults to 'cover' when a cover is given, otherwise 'plain'
//   cover    asset path tail of the cover (Poster.jsx), for variant 'cover'
//   title    the dialog's title, e.g. 'Can’t play this file'
//   body     the one sentence under it
//   icon     glyph name for the mark before the title, 'error' by default (the red
//            circled ! 46x46); an error always carries icon and text, never a
//            colour alone. `icon: null` drops it
//   action   { label, flag, focus, kind } - the single action, e.g. Back.
//            `kind` is the design system's button (default 'btn-primary');
//            `focus` gives it the small brackets and the pill
//   children anything else between the body and the action
//
// The panel itself is the design system's `.t-panel`; size and placement are
// mock.css `.dialog`.
export function Dialog({ variant, cover, title, body, icon = 'error', action, children }) {
  const kind = variant ?? (cover ? 'cover' : 'plain');

  return (
    <div className="dialog t-panel">
      <div className="dialog-row">
        {kind === 'cover' ? <Poster src={cover} /> : null}
        <div className={kind === 'plain' ? 'dlg-body' : undefined}>
          <h1>
            {icon ? glyph(icon) : null}
            {title}
          </h1>
          {body ? <p>{body}</p> : null}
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
