// Frame fixture - data only. No markup, no classes, no sizes.
//
// 80: the Inputs row. An input source is a device, not an app: the card's art box
// holds an outline glyph (the `icon` token, no artwork) and the card carries the
// device's own label. The one source this box cannot switch to keeps its place,
// dims, and says why (state + the weak mark).
//
// Card props used here: icon (instead of art), title, focus { id, flag }, inert,
// state, brackets, weak - see API.md A1 and Card's own icon-art prop (shared-file
// work, landed by the stage-0 writer).
export default {
  id: '80-input-row',
  documentTitle: 'v0.2 · 80 Input sources row',
  view: 'rows',
  sheets: ['v02'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 80',
    name: 'Input sources',
    note: 'HomeRow.kind = INPUT: HDMI devices as cards, a device not an app. OK runs select_input; a source this box cannot switch to stays focusable and says why.',
  },
  screen: {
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
        meta: 5,
        cards: [
          { art: 'artwork/dune-part-two.jpg', title: 'Dune: Part Two', progress: 32 },
          { art: 'artwork/the-last-of-us.jpg', title: 'The Last of Us', progress: 68 },
          { art: 'artwork/the-batman.jpg', title: 'The Batman', progress: 61 },
          { art: 'artwork/interstellar.jpg', title: 'Interstellar', progress: 74 },
        ],
      },
      {
        title: 'Inputs',
        meta: 3,
        specTag: 'Devices, not apps · OK switches the input',
        cards: [
          { icon: 'hdmi-port', title: 'PlayStation 5', focus: { id: 'inputs/playstation-5', flag: 'Focus' } },
          { icon: 'hdmi-port', title: 'Sky box' },
          { icon: 'hdmi-port', title: 'Nintendo Switch', inert: true, brackets: true, weak: true, state: 'Can’t switch' },
        ],
      },
    ],
    hint: {
      text: "Each entry is the device's own label (input.label) with its port icon: no app icons and no input picker of our own. select_input's strategy decides what OK does: switch straight to it, open the system picker, or say it cannot be switched.",
      variant: 'in-hint',
    },
  },
};
