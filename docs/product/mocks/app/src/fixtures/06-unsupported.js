// Frame fixture - data only. No markup, no classes, no sizes, no colour, no
// font size, no radius.
//
// 12.0 · 6 Cannot play: the item's cover and one sentence over the launcher,
// which stays behind - never black. Focus is on Back (the remote's Back key does
// the same). v0.1 does not transcode.
//
// API.md A3/A4: `view: 'underDialog'` - `screen.behind` (the launcher layer) +
// `screen.dialog`. A1: the single focus is on the dialog action, as
// `focus: { id, flag }` - no standalone flag. A2: the layer behind carries
// `dimmed: true` (the 0.42 is mock.css `.behind`'s value, not fixture data), and
// per A1 a layer behind an overlay draws no focus of its own - so no card in
// `behind` carries `focus`. The dialog is Dialog's own prop set (cover variant,
// the red circled !, title, one sentence, one action).
export default {
  id: '06-unsupported',
  documentTitle: '12.0 · 6 Cannot play',
  view: 'underDialog',
  caption: {
    tag: 'SPEC',
    num: 'v0.1 · 12.0 · 6',
    name: 'Cannot play',
    note: "Cover + message, launcher stays behind — never black. Focus on Back (the remote's Back key does the same). v0.1 does not transcode.",
  },
  screen: {
    behind: {
      dimmed: true,
      topBar: {
        wordmark: 'Station',
        search: {},
        settings: {},
        net: { online: true },
        clock: '21:15',
      },
      rows: [
        {
          title: 'Continue watching',
          meta: 4,
          cards: [
            { art: 'artwork/dune-part-two.jpg', title: 'Dune: Part Two', progress: 32 },
            { art: 'artwork/the-last-of-us.jpg', title: 'The Last of Us', progress: 68 },
            { art: 'artwork/the-batman.jpg', title: 'The Batman', progress: 61 },
            { art: 'artwork/interstellar.jpg', title: 'Interstellar', progress: 74 },
          ],
        },
        {
          title: 'Recently played',
          meta: 3,
          cards: [
            { art: 'artwork/hdmi-gaming.jpg', title: 'Harbor Run' },
            { art: 'artwork/the-batman.jpg', title: 'The Batman' },
            { art: 'wallpapers/city.jpg', title: 'Night Signal' },
          ],
        },
      ],
    },
    dialog: {
      variant: 'cover',
      cover: 'artwork/interstellar.jpg',
      icon: 'error',
      title: 'Can’t play this file',
      body: 'Interstellar uses a format this box can’t play.',
      action: { label: 'Back', focus: { id: 'dialog:back', flag: 'Focus' } },
    },
  },
};
