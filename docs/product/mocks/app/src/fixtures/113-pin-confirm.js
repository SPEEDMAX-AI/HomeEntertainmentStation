// Frame fixture - data only. No markup, no class names, no colour, no font size,
// no radius.
//
// 113-pin-confirm (v0.2 · 113): setting a PIN, second entry - the settings page
// around the same keypad the lock screen uses: breadcrumb, page title, four
// dots, one hint line, the 3x4 pad, one hint sentence.
//
// Frozen API (API.md): view `pinPage` (A3: PageHead + PinDots + LockMessage +
// Keypad, shared with 112 and the lock screens); `Keypad` takes `keys`
// (id, label, kind), `focus`, the A1 `flag`; the delete glyph is U+232B.
// The page column is the Screen variant the frame itself writes.
//
// One submission: both entries are compared locally and only a matching pair is
// sent as PUT /v1/lock/pin (the mismatch copy is in FAILURE-COPY.md).
export default {
  id: '113-pin-confirm',
  documentTitle: 'v0.2 · 113 Set a PIN — confirm',
  view: 'pinPage',
  sheets: ['v02', 'lock'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 113',
    name: 'Set a PIN — type it again',
    note: 'The second entry clears both if they differ (copy in FAILURE-COPY.md). Only a matching pair is sent as PUT /v1/lock/pin.',
  },
  screen: {
    // no top bar: the lock screen and its settings pages never show the bar
    variant: 'bare pin-page',
    topBar: null,
    caps: 'Menu › Settings › Lock screen',
    pageTitle: 'Type it again',
    dots: { length: 4, filled: 1 },
    message: 'Same 4 digits again',
    keypad: {
      keys: [
        { id: '1', label: '1' },
        { id: '2', label: '2' },
        { id: '3', label: '3' },
        { id: '4', label: '4' },
        { id: '5', label: '5' },
        { id: '6', label: '6' },
        { id: '7', label: '7' },
        { id: '8', label: '8' },
        { id: '9', label: '9' },
        { id: 'delete', label: '⌫' },
        { id: '0', label: '0' },
        { id: 'ok', label: 'OK', kind: 'confirm' },
      ],
      focus: '5',
      flag: 'Focus',
    },
    hint: 'If the two entries are different, both are cleared and the page starts over with Set a PIN.',
  },
};
