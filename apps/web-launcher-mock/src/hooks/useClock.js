import { useEffect, useState } from 'react';

export function useClock() {
  const [now, setNow] = useState(() => new Date());

  useEffect(() => {
    const timer = window.setInterval(() => setNow(new Date()), 1000);
    return () => window.clearInterval(timer);
  }, []);

  const month = now.getMonth();
  const year = now.getFullYear();
  const calendarLeading = (new Date(year, month, 1).getDay() + 6) % 7;
  const calendarDays = Array.from({ length: calendarLeading }, () => null).concat(
    Array.from({ length: new Date(year, month + 1, 0).getDate() }, (_, index) => index + 1),
  );

  return {
    now,
    time: new Intl.DateTimeFormat('en', { hour: '2-digit', minute: '2-digit', hour12: false }).format(now),
    seconds: String(now.getSeconds()).padStart(2, '0'),
    date: new Intl.DateTimeFormat('en', { weekday: 'short', month: 'short', day: 'numeric' }).format(now),
    weekday: new Intl.DateTimeFormat('en', { weekday: 'long' }).format(now),
    monthYear: new Intl.DateTimeFormat('en', { month: 'long', year: 'numeric' }).format(now),
    calendarDays,
  };
}
