// v0.2 · 101 Lock screen — three digits in
// Frame: docs/product/mocks/101-lock-typed.html, reference pixels: 101-lock-typed.png
// Data only: no markup, no class names, no sizes, no colours.
// `view: 'lock'` is my proposed shape name for the lock screens; it follows the
// frozen API when the design line publishes it.
export default {
  id: '101-lock-typed',
  documentTitle: 'v0.2 · 101 Lock screen — three digits in',
  view: 'lock',
  sheets: ['lock'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 101',
    name: 'Lock screen — three digits in',
    note: "Three dots filled. OK on the pad submits (the remote's OK does the same); delete takes one digit back.",
  },
  screen: {
    // The lock screen: no top bar, the heavier lock veil, one centred column.
    variant: 'bare lock-bg',
    brand: 'Station', // drawn uppercase (STATION) by the wordmark
    clock: '21:15', // pinned; a still frame is the spec
    pin: {
      length: 4,
      filled: 3,
    },
    // The one line under the dots. tone: 'info' | 'error' — a token, not a colour.
    message: {
      text: 'Enter your 4-digit PIN',
      tone: 'info',
    },
    keypad: {
      // 12 keys in visual row-major order: 1 2 3 / 4 5 6 / 7 8 9 / delete 0 OK.
      // `label` is the literal glyph on the key: the delete key is the character
      // U+232B (⌫), not an SVG icon — that is what the reference PNG shows.
      keys: [
        { id: '1', label: '1' },
        { id: '2', label: '2' },
        { id: '3', label: '3' },
        { id: '4', label: '4' },
        { id: '5', label: '5' },
        { id: '6', label: '6' },
        { id: '7', label: '7' },
        { id: '8', label: '8' },
        { id: '9', label: '9', focus: { id: 'key:9', flag: 'Focus' } },
        { id: 'back', label: '⌫', kind: 'delete' },
        { id: '0', label: '0' },
        { id: 'ok', label: 'OK', kind: 'confirm' },
      ],
      weak: false, // true = brackets at 45 % (API.md: Keypad.weak)
      disabled: false, // true while the hub is cooling down
    },
  },
};
