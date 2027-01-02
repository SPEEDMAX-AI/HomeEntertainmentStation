// Frame fixture - data only. No markup, no classes, no sizes.
//
// 12.0 · 6 Cannot play: the item's cover and one sentence over the launcher,
// which stays behind - never black. Focus is on Back (the remote's Back key does
// the same). v0.1 does not transcode.
//
// `view: 'dialog'` and `screen.behind` are the shape this frame needs and the
// layer does not have yet (src/views/index.js has `rows` only; Dialog.jsx exists,
// the dimmed launcher wrapper does not) - see app/DEMAND-b.md. The launcher's own
// focus is suspended while the dialog is up, so no card carries `focus`.
export default {
  id: '06-unsupported',
  documentTitle: '12.0 · 6 Cannot play',
  view: 'dialog',
  caption: {
    tag: 'SPEC',
    num: 'v0.1 · 12.0 · 6',
    name: 'Cannot play',
    note: "Cover + message, launcher stays behind — never black. Focus on Back (the remote's Back key does the same). v0.1 does not transcode.",
  },
  screen: {
    behind: {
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
      poster: 'artwork/interstellar.jpg',
      title: 'Can’t play this file',
      message: 'Interstellar uses a format this box can’t play.',
      action: { label: 'Back', flag: 'Focus', focus: true },
    },
  },
};
