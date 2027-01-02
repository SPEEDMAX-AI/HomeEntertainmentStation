// Frame fixture - data only. No markup, no classes, no colour, no font size,
// no radius.
//
// 112-pin-set (v0.2 · 112): the first of the two PIN entries. Frozen API: the
// `pinPage` view (API.md §9, owned by batch h) - `PageHead`, `PinDots`,
// `LockMessage`, `PinKeypad`, `Hint`, on the `bare pin-page` column.
//
// Field names frozen by the design line: `page { kicker, title }`,
// `pin { length, filled }`, `message { text, tone }`, `keypad { container,
// keys }` with keys `{ id, label, kind }` and focus as `focus: true` + `flag`
// on the key (API.md §8 A1), `hint { text, variant }`.
export default {
  id: '112-pin-set',
  documentTitle: 'v0.2 · 112 Set a PIN',
  view: 'pinPage',
  sheets: ['v02', 'lock'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 112',
    name: 'Set a PIN — first entry',
    note: 'Same keypad as the lock screen. Four digits, then the same four again (113). The hub stores a salted hash, never the digits.',
  },
  page: {
    kicker: 'Menu › Settings › Lock screen',
    title: 'Set a PIN',
  },
  screen: {
    variant: 'bare pin-page',
    topBar: null,
    pin: { length: 4, filled: 2 },
    message: { text: 'Pick 4 digits' },
    keypad: {
      container: 'pin-pad',
      keys: [
        { id: '1', label: '1' },
        { id: '2', label: '2' },
        { id: '3', label: '3', focus: true, flag: 'Focus' },
        { id: '4', label: '4' },
        { id: '5', label: '5' },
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
      text: 'Two digits in. OK on the pad moves on to typing the same PIN again; delete takes one digit back.',
      variant: 'lock-hint',
    },
  },
};
