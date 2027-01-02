import { FocusRing } from '../FocusRing.jsx';
import { focusFlag } from './focus.js';
import { Button } from './Button.jsx';

// SourceRow - one connected content source (`mock.css .folder`): the folder's
// name, the hub's state line under it, and the button that removes it.
//
// Props
//   label     the folder's last segment, never a path
//   sub       the hub's state with the On/Off prefix dropped: '42 items' or 'Error'
//   subError  true: `.sub.err` for the failed scan
//   focus     this row draws the large brackets and the pill above its box
//   flag      the pill text, e.g. 'Focus · OK removes it'
//   action    { label: 'Remove' } - OK on the focused row goes straight through it,
//             no confirm; removing never deletes files
//
// The row's own box is the tokenised `--row-surface` / `--row-border` /
// `--row-radius` (API.md §5 C), so the deferred open-row look is one CSS edit here.
export function SourceRow({ label, sub, subError, focus, flag, action }) {
  const pill = focusFlag(focus, flag);
  return (
    <div className={focus ? 'folder focus' : 'folder'}>
      {focus ? <FocusRing size="lg" /> : null}
      {pill ? <span className="flag">{pill}</span> : null}
      <div>
        {label}
        {sub ? <div className={subError ? 'sub err' : 'sub'}>{sub}</div> : null}
      </div>
      {action ? <Button {...action} /> : null}
    </div>
  );
}
