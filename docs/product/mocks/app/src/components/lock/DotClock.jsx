// DotClock - the dot-matrix time with the design system's clean two-dot colon
// (`.dcolon`), the same mark the top bar clock draws. One place for the colon
// markup so the lock header and TopBar cannot drift (API.md §4).
//
// Props
//   time       'HH:MM' from the fixture; a still frame pins it
//   className  the frame's clock class: 'lock-clock dot-txt' (lock header)
//
// Face, weight, size and tracking are speed.css / lock.css; nothing here
// decides one.
export function DotClock({ time, className = 'lock-clock dot-txt' }) {
  const [hours, minutes] = time.split(':');
  return <span className={className}>{hours}<span className="dcolon"><i /><i /></span>{minutes}</span>;
}
