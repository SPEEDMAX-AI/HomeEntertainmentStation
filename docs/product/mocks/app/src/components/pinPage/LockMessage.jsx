// LockMessage - the one line under the PIN dots: the prompt, or the hub's
// refusal in the error tone.
//
// Props
//   text  the sentence, e.g. 'Pick 4 digits'
//   tone  'info' (default) or 'error' - lock.css `.lock-msg` / `.lock-msg.err`;
//         a token, not a colour in the fixture
//
// Size, weight and alignment are lock.css `.lock-msg` (left-aligned under
// `.pin-page`, centred on the lock screen). The lock 102 `!` (API.md §5 E) is
// not drawn by 112/113 and has no prop here yet.
export function LockMessage({ text, tone = 'info' }) {
  return <div className={tone === 'error' ? 'lock-msg err' : 'lock-msg'}>{text}</div>;
}
