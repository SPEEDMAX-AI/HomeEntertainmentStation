// Frame fixture - data only. No markup, no classes, no sizes.
//
// A PIN page: crumbs + page title, the four dots, one message line, the pad and
// the hint. `pin-pad` is the `bare pin-page` column (lock.css aligns it to the
// page title instead of the centre).
//
//   dots     { count, filled } - hollow dots vs the digits typed so far
//   message  the line under the dots
//   pad      Keypad props for the pin-pad container (Keypad.jsx): keys of
//            { label, focus, flag, confirm }
//   hint     the line under the pad
//
// `confirm` marks the accent key (OK); it is state, not a colour.
export default {
  id: '112-pin-set',
  documentTitle: 'v0.2 · 112 Set a PIN',
  view: 'pin',
  sheets: ['v02', 'lock'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 112',
    name: 'Set a PIN — first entry',
    note: 'Same keypad as the lock screen. Four digits, then the same four again (113). The hub stores a salted hash, never the digits.',
  },
  screen: {
    variant: 'bare pin-page',
    topBar: null,
    header: {
      crumbs: 'Menu › Settings › Lock screen',
      title: 'Set a PIN',
    },
    pin: {
      dots: { count: 4, filled: 2 },
      message: 'Pick 4 digits',
      pad: {
        container: 'pin-pad',
        keys: [
          { label: '1' },
          { label: '2' },
          { label: '3', focus: true, flag: 'Focus' },
          { label: '4' },
          { label: '5' },
          { label: '6' },
          { label: '7' },
          { label: '8' },
          { label: '9' },
          { label: '⌫' },
          { label: '0' },
          { label: 'OK', confirm: true },
        ],
      },
      hint: 'Two digits in. OK on the pad moves on to typing the same PIN again; delete takes one digit back.',
    },
  },
};
