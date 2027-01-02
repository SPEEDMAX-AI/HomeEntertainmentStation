// Frame fixture - data only. No markup, no classes, no sizes.
//
// 110-lock-settings (v0.2 · 110) - the lock screen page: the switch, then Change
// PIN. The focus ring is on the switch, not on its row. Turning the switch on with
// no PIN set goes to 112 first; until a PIN exists the second row reads Set PIN.
// The frame links v02.css and lock.css, as its hand-written HTML does.
export default {
  id: '110-lock-settings',
  documentTitle: 'v0.2 · 110 Lock screen settings',
  view: 'settings',
  sheets: ['v02', 'lock'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 110',
    name: 'Lock screen settings',
    note: 'The switch plus Change PIN. Turning it on with no PIN set goes to 112 first; the row reads Set PIN until one exists.',
  },
  screen: {
    variant: 'bare',
    topBar: null,
    page: { kicker: 'Menu › Settings › Lock screen', title: 'Lock screen' },
    items: [
      {
        variant: 'set-row',
        icon: 'lock',
        label: 'Ask for a PIN when this box starts',
        sub: 'Off by default · sleep and wake never ask',
        control: { kind: 'switch', on: true, focus: true, flag: 'Focus' },
      },
      {
        variant: 'set-row',
        icon: 'key',
        label: 'Change PIN',
        sub: '4 digits, typed on this TV',
        go: '›',
      },
    ],
    hint: 'The PIN is a short code entered here with the remote — nothing is typed on a phone. The hub keeps only a salted hash. Restore defaults does not touch this page.',
  },
};
