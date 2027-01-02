import { useEffect, useState } from 'react';

// The wall clock the top bar and the lock screen draw.
//
// A still frame is the spec, so a fixture pins its clock (`clock: '21:15'`) and
// TopBar never touches this hook. A frame that leaves the clock out - the
// walkthrough, a dev window - follows the wall clock instead, in the same
// Intl shape apps/web-launcher-mock uses.
export function useClock() {
  const [now, setNow] = useState(() => new Date());

  useEffect(() => {
    const timer = window.setInterval(() => setNow(new Date()), 1000);
    return () => window.clearInterval(timer);
  }, []);

  return {
    now,
    time: new Intl.DateTimeFormat('en', { hour: '2-digit', minute: '2-digit', hour12: false }).format(now),
  };
}
