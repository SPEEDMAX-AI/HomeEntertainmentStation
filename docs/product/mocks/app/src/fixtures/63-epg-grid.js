// Frame fixture - data only. No markup, no class names, no colour, no font size,
// no radius.
//
// 63-epg-grid (v0.2 · 63): the live guide - channels down the left, time across
// the top, one cell per programme. Additive: the channel list with now / next
// (51) is the v0.1 original shape for this data, and it stays.
//
// Frozen API (API.md): the view is `epg-grid`, this family's own file; the page
// head is the shared PageTitle over the same bare screen 51 uses; the footer line
// is `Hint`; the bar inside the programme on now is the shared `ProgressBar`
// `kind: 'live'` (which is why this frame links the live sheet).
//
// Time is the hub's: the axis labels and each programme's range are strings the
// hub sends, and the shell does not read a local clock to place anything. A
// programme carries its duration in slots (`span`), so a channel's programmes run
// back to back from the first slot and the fixture never repeats a position.
//
// The five channels are the News group 51 already draws, two hours instead of
// now / next: the same names, the same numbers, the same 'no programme info'
// channel with its row kept rather than a hole.
export default {
  id: '63-epg-grid',
  documentTitle: 'v0.2 · 63 EPG grid',
  view: 'epg-grid',
  sheets: ['live'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 63',
    name: 'EPG grid',
    note: 'Additive — the channel list with now / next (51) is the v0.1 original; this channels × time grid is new and needs a day-long schedule the contract does not carry yet.',
  },
  screen: {
    // no top bar on this frame, so the grid gets the height
    variant: 'bare',
    page: {
      caps: 'Live',
      title: 'Guide',
      specTag: 'Guide grid · 5 channels × 2 hours · 14 programmes',
    },
    // the axis: one label per half-hour slot, 22:00 → 00:00
    slots: ['22:00', '22:30', '23:00', '23:30'],
    channels: [
      {
        number: 1,
        name: 'News 24',
        programmes: [
          {
            title: 'News at nine',
            timeRange: '22:00–22:30',
            span: 1,
            progress: 60,
            focus: { id: 'guide/news-24/news-at-nine', flag: 'Focus · OK plays' },
          },
          { title: 'Weather', timeRange: '22:30–23:00', span: 1 },
          { title: 'Late bulletin', timeRange: '23:00–23:30', span: 1 },
          { title: 'Night desk', timeRange: '23:30–00:00', span: 1 },
        ],
      },
      {
        number: 2,
        name: 'World Desk',
        programmes: [
          { title: 'Europe tonight', timeRange: '22:00–22:30', span: 1, progress: 45 },
          { title: 'Business day', timeRange: '22:30–23:00', span: 1 },
          { title: 'Asia open', timeRange: '23:00–00:00', span: 2 },
        ],
      },
      {
        number: 3,
        name: 'Harbour News',
        programmes: [
          { title: 'Tonight at six', timeRange: '22:00–22:30', span: 1, progress: 63 },
          { title: 'Harbour lights', timeRange: '22:30–23:00', span: 1 },
          { title: 'Late bulletin', timeRange: '23:00–23:30', span: 1 },
          { title: 'Overnight', timeRange: '23:30–00:00', span: 1 },
        ],
      },
      {
        number: 4,
        name: 'Weather Now',
        // the hub sent no programme for this channel: the row keeps its place and
        // says so, as it does on 50 and 51
        programmes: [],
        empty: 'No programme info',
      },
      {
        number: 5,
        name: 'Money Hour',
        programmes: [
          { title: 'Markets close', timeRange: '22:00–23:00', span: 2, progress: 20 },
          { title: 'Asia open', timeRange: '23:00–23:30', span: 1 },
          { title: 'Closing bell', timeRange: '23:30–00:00', span: 1 },
        ],
      },
    ],
    hint: {
      text: 'Programme names, the range each one runs and the bar on the programme on now all come from the hub; the shell does not read the local clock to place them.',
      variant: 'epg-hint',
    },
  },
};
