import { ErrorIcon } from '../icons.jsx';
import { FocusRing } from '../FocusRing.jsx';
import { asset } from '../../assets.js';

// DialogPanel - the notice the frames draw over the dimmed launcher. `components/
// Dialog.jsx` is the shared, read-only one; this family owns the two variants the
// six underDialog frames need and the markup the frames themselves use.
//
// Props (all data, no markup)
//   variant  'cover' - the 172x248 cover beside the message (06, 61)
//            'plain' - icon and text only (52, 72, 81, 92)
//   cover    asset path tail for the cover, e.g. 'artwork/interstellar.jpg'
//   icon     'error' - the red circled ! (46 px, .err-ico); omitted draws no icon
//   title    the dialog's title, e.g. 'Can’t play this file'
//   body     the one sentence under it
//   action   { label, focus: { id, flag } } - the single action. `focus` gives it
//            the small brackets and the pill; the action is the only focus the
//            frame draws.
//
// Size, placement, panel, cover and pill geometry are mock.css `.dialog`,
// `.dialog-row`, `.cover`, `.hit` and `.dialog .hit .flag`. The body class is
// `.dlg-body` for all six frames: the v0.2 rules that share the name (1040 px,
// live.css's `.lv-fail-body` 980 px) never bind inside a 1040 px panel with 60 px
// padding, so the fixture does not need to name either.
export function DialogPanel({ variant = 'plain', cover, icon, title, body, action })
 {
  return (
    <div className="dialog t-panel">
      <div className="dialog-row">
        {variant === 'cover' && cover ? <img className="cover" src={asset(cover)} alt="" /> : null}
        <div className="dlg-body">
          <h1>
            {icon === 'error' ? <ErrorIcon /> : null}
            {title}
          </h1>
          {body ? <p>{body}</p> : null}
          {action ? (
            <span className={action.focus ? 'btn btn-primary hit focus' : 'btn btn-primary hit'}>
              {action.focus ? <FocusRing size="sm" /> : null}
              {action.label}
              {action.focus?.flag ? <span className="flag">{action.focus.flag}</span> : null}
            </span>
          ) : null}
        </div>
      </div>
    </div>
  );
}
