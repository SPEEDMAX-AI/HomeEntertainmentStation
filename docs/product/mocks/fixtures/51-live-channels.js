// Data-only fixture for docs/product/mocks/51-live-channels.html (SPEC v0.2 · 51).
// Plain data — no markup, no components, no styling decisions.
// One group's channels, reached from a live row's viewAll card: per channel the number, the
// name, the hub's now with its progress, and next. No all-day grid and no catch-up.
//
// `now` is the same two-case value as in 50-live-rows: a programme the hub sent, or nothing
// known about it — then the row keeps its place, says so, and leaves `next` empty.
// Times are hub-provided strings (`startsAt` / `endsAt` formatted by the shell); the frame
// does not read a local clock for them.

export const caption = {
  pill: 'SPEC',
  num: 'v0.2 · 51',
  screenName: 'Live — group channels',
  em: "One group's channels: number, name, the hub's now with its progress, and next. OK plays. No all-day grid and no catch-up in v0.2.",
};

// `bare`: no top bar, so the page starts higher (mock.css .screen.bare).
export const screen = { layout: 'bare', caps: 'Live', title: 'News' };

// One focus per screen: the whole first channel row takes the brackets.
export const focusFlag = 'Focus · OK plays';

export const channels = [
  {
    id: 'ch-1',
    number: 1,
    name: 'News 24',
    focus: true,
    now: { kind: 'programme', title: 'News at nine', timeRange: '22:00–22:30', progress: 55 },
    next: { label: 'Next', title: 'Weather', at: '22:30' },
  },
  {
    id: 'ch-2',
    number: 2,
    name: 'World Desk',
    now: { kind: 'programme', title: 'Europe tonight', timeRange: '22:00–22:45', progress: 45 },
    next: { label: 'Next', title: 'Business day', at: '22:45' },
  },
  {
    id: 'ch-3',
    number: 3,
    name: 'Harbour News',
    now: { kind: 'programme', title: 'Tonight at six', timeRange: '22:00–22:30', progress: 63 },
    next: { label: 'Next', title: 'Late bulletin', at: '22:30' },
  },
  {
    // No EPG from the hub: no bar, `No programme info`, and the next column stays empty
    // rather than holding a made-up programme.
    id: 'ch-4',
    number: 4,
    name: 'Weather Now',
    now: { kind: 'missing', text: 'No programme info' },
    next: null,
  },
  {
    id: 'ch-5',
    number: 5,
    name: 'Money Hour',
    now: { kind: 'programme', title: 'Markets close', timeRange: '22:00–23:00', progress: 20 },
    next: { label: 'Next', title: 'Asia open', at: '23:00' },
  },
];

// Footer hint: where the programme names, times and bar come from.
export const hint = 'Programme names, times and the progress bar all come from the hub (now / next, progressMs); the shell does not read the local clock to work them out.';
