// Frame fixture - data only. No markup, no classes, no colour, no font size,
// no radius.
//
// 113-pin-confirm (v0.2 · 113): the second PIN entry on the same `pinPage` view
// as 112 (API.md §9). One digit in, focus on `5`, message `Same 4 digits again`.
// Nothing is submitted from this page until both entries match.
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
  page: {
    kicker: 'Menu › Settings › Lock screen',
    title: 'Type it again',
  },
  screen: {
    variant: 'bare pin-page',
    topBar: null,
    pin: { length: 4, filled: 1 },
    message: { text: 'Same 4 digits again' },
    keypad: {
      container: 'pin-pad',
      keys: [
        { id: '1', label: '1' },
        { id: '2', label: '2' },
        { id: '3', label: '3' },
        { id: '4', label: '4' },
        { id: '5', label: '5', focus: true, flag: 'Focus' },
        { id: '6', label: '6' },
        { id: '7', label: '7' },
        { id: '8', label: '8' },
        { id: '9', label: '9' },
        { id: 'back', label: '⌫', kind: 'delete' },
        { id: '0', label: '0' },
        { id: 'ok', label: 'OK', kind: 'confirm' },
      ],
    },
    hint: {
      text: 'If the two entries are different, both are cleared and the page starts over with Set a PIN.',
      variant: 'lock-hint',
    },
  },
};
