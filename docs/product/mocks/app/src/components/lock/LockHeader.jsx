import { DotClock } from './DotClock.jsx';

// LockHeader - the lock screen's own header: the STATION wordmark and the
// clock, with no tabs, no Search/Settings and no network status - the lock
// screen has no top bar.
//
// Props
//   brand  the wordmark text, 'Station' (lock.css uppercases it)
//   clock  'HH:MM', pinned by the fixture
//
// The wordmark face/weight and the clock's larger size are lock.css
// (`.lock-brand`, `.lock-clock`).
export function LockHeader({ brand, clock }) {
  return (
    <>
      <span className="lock-brand">{brand}</span>
      <DotClock time={clock} />
    </>
  );
}
