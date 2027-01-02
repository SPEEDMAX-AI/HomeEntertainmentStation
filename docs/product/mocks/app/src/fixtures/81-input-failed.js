// Frame fixture - data only. No markup, no classes, no sizes.
//
// 81: the cannot-switch dialog over the dimmed Inputs row. The screen behind the
// dialog draws no ring, no weak mark and no pill - focus is on the dialog's Back.
// The dialog has no poster: icon + title + one sentence + one action.
//
// `behind` is the rows layer (topBar + rows); `dialog` is Dialog's props with
// variant 'plain' - no cover, icon 'error'.
export default {
  id: '81-input-failed',
  documentTitle: 'v0.2 · 81 Input cannot switch',
  view: 'underDialog',
  sheets: ['v02'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 81',
    name: 'Input sources — cannot switch',
    note: 'PRD 13.2: when the input cannot be switched one sentence says why — never a black screen. Same dialog as 12.0·6; Back returns.',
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
          title: 'Inputs',
          meta: 3,
          cards: [
            { icon: 'hdmi-port', artVariant: 'in-art', title: 'PlayStation 5' },
            { icon: 'hdmi-port', artVariant: 'in-art', title: 'Sky box' },
            { icon: 'hdmi-port', artVariant: 'in-art', title: 'Nintendo Switch', inert: true, state: 'Can’t switch' },
          ],
        },
      ],
    },
    dialog: {
      variant: 'plain',
      icon: 'error',
      title: 'Can’t switch to Nintendo Switch',
      body: "This box has no way to change the TV's input, and that is the only reason it cannot switch. Use the TV remote to pick that input.",
      action: { label: 'Back', focus: { id: 'dialog:back', flag: 'Focus' } },
    },
  },
};
