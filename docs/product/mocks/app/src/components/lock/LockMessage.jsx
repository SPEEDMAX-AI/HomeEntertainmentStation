// LockMessage - the one line under the PIN dots: the hint, or the red reason
// the last try failed.
//
// Props
//   text  the sentence; the words are the fixture's
//   tone  'info' (quiet --ink-2) | 'error' (--status-err-ink)
//
// No icon today: the design system wants a red `!` on an error line, but the
// lock-102 frame does not draw it and the fix is deferred to v0.3 (API.md §5 E).
// `tone` is the token that keeps that a one-file change here - when E lands it
// becomes the `icon` prop this component adds, and no fixture moves.
export function LockMessage({ text, tone }) {
  return <div className={tone === 'error' ? 'lock-msg err' : 'lock-msg'}>{text}</div>;
}
