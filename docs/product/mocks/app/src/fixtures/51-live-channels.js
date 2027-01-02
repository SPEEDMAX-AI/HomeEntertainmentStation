// Frame fixture - data only. No markup, no classes, no sizes.
//
// 51-live-channels: one group's channels, reached from a live row's viewAll card
// on 50. Per channel the number, the name, the hub's now with its progress, and
// next. No all-day grid and no catch-up in v0.2.
//
// `now` is a two-case value, the same one 50 shows on a card: a programme the hub
// sent (name, time range, progress) or nothing known about it, in which case the
// row keeps its place, says so, and leaves `next` empty rather than drawing a
// programme nobody sent. Times are the hub's strings - the shell does not read a
// local clock to work them out.
//
// Asked for in ../DEMAND-batch-l.md: the `liveGroup` view and the `ChannelRow`
// component - this frame is not the rows shape.
export default {
  id: '51-live-channels',
  documentTitle: 'v0.2 · 51 Live group',
  view: 'liveGroup',
  sheets: ['live'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 51',
    name: 'Live — group channels',
    note: "One group's channels: number, name, the hub's now with its progress, and next. OK plays. No all-day grid and no catch-up in v0.2.",
  },
  screen: {
    // No top bar on this frame, so the page starts higher.
    variant: 'bare',
    page: { caps: 'Live', title: 'News' },
    channels: [
      {
        number: 1,
        name: 'News 24',
        focus: true,
        flag: 'Focus · OK plays',
        now: { kind: 'programme', title: 'News at nine', timeRange: '22:00–22:30', progress: 55 },
        next: { label: 'Next', title: 'Weather', at: '22:30' },
      },
      {
        number: 2,
        name: 'World Desk',
        now: { kind: 'programme', title: 'Europe tonight', timeRange: '22:00–22:45', progress: 45 },
        next: { label: 'Next', title: 'Business day', at: '22:45' },
      },
      {
        number: 3,
        name: 'Harbour News',
        now: { kind: 'programme', title: 'Tonight at six', timeRange: '22:00–22:30', progress: 63 },
        next: { label: 'Next', title: 'Late bulletin', at: '22:30' },
      },
      {
        number: 4,
        name: 'Weather Now',
        now: { kind: 'missing', text: 'No programme info' },
        next: null,
      },
      {
        number: 5,
        name: 'Money Hour',
        now: { kind: 'programme', title: 'Markets close', timeRange: '22:00–23:00', progress: 20 },
        next: { label: 'Next', title: 'Asia open', at: '23:00' },
      },
    ],
    hint: {
      text: 'Programme names, times and the progress bar all come from the hub (now / next, progressMs); the shell does not read the local clock to work them out.',
      variant: 'lv-hint',
    },
  },
};
