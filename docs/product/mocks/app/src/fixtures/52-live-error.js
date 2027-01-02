// Frame fixture - data only. No markup, no classes, no sizes.
//
// v0.2 · 52 Live source is not answering: the live home page, dimmed as a whole,
// behind a notice that says the source did not answer. The words and the piped
// channels are ../52-live-error.html's; every decision about how they look is
// the component that draws them and mock.css / live.css.
//
// `underDialog` (frozen API §3): the launcher layer in `screen.behind`, dimmed as a
// whole by the view, and the notice in `screen.dialog` — a `plain` dialog, no cover.
export default {
  id: '52-live-error',
  documentTitle: 'v0.2 · 52 Live source failed',
  view: 'underDialog',
  sheets: ['live'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 52',
    name: 'Live — source is not answering',
    note: 'A readable notice, not a blank row. OK tries the source again; Back closes it. Channels from the last scan stay playable.',
  },
  screen: {
    behind: {
      // §2: the launcher layer behind an overlay carries the dim, never a scrim.
      dimmed: true,
      // TopBar's own defaults are what this frame draws; only the clock is pinned.
      topBar: { clock: '21:15' },
      // The channels and programmes from the last successful scan. A channel has
      // no poster: the art box carries the live channel's TV glyph (`live-tv`)
      // and live.number, the second line is now.title and the bar is
      // progressMs. `meta` is the hub's count for the row, not the number of
      // cards drawn.
      rows: [
        {
          title: 'Favourites',
          meta: 5,
          cards: [
            { variant: 'lv', icon: 'live-tv', number: 1, title: 'News 24', sub: 'News at nine', progress: 55 },
            { variant: 'lv', icon: 'live-tv', number: 12, title: 'Sport 1', sub: 'Harbour derby', progress: 30 },
            { variant: 'lv', icon: 'live-tv', number: 20, title: 'Cinema One', sub: 'Late feature', progress: 8 },
            { variant: 'lv', icon: 'live-tv', number: 31, title: 'Nature HD', sub: 'Rivers of the north', progress: 72 },
          ],
        },
      ],
    },
    // The only action is `Try again`; Back closes the panel. The source name and
    // the channel count are the mock's own wording, not shell formatting.
    dialog: {
      variant: 'plain',
      icon: 'error',
      title: 'Live source is not answering',
      body: 'Home IPTV did not answer. The 1,026 channels and their programmes from the last scan are still here, and they still play.',
      action: { label: 'Try again', focus: { id: 'dialog:try-again', flag: 'Focus' } },
    },
  },
};
