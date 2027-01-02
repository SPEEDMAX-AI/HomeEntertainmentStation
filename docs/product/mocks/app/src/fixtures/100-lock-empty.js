// v0.2 · 100 Lock screen — empty
// Frame: docs/product/mocks/100-lock-empty.html, reference pixels: 100-lock-empty.png
// Data only: no markup, no class names, no sizes, no colours.
// `view: 'lock'` is my proposed shape name for the lock screens; it follows the
// frozen API when the design line publishes it.
export default {
  id: '100-lock-empty',
  documentTitle: 'v0.2 · 100 Lock screen — empty',
  view: 'lock',
  sheets: ['lock'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 100',
    name: 'Lock screen — empty',
    note: 'Boot only, and only when the lock is on. While it is up: no shell:focus, no action plan. The PIN is typed here on the TV.',
  },
  screen: {
    // The lock screen: no top bar, the heavier lock veil, one centred column.
    variant: 'bare lock-bg',
    brand: 'Station', // drawn uppercase (STATION) by the wordmark
    clock: '21:15', // pinned; a still frame is the spec
    pin: {
      length: 4,
      filled: 0,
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
        { id: '1', label: '1', focus: { id: 'key:1', flag: 'Focus' } },
        { id: '2', label: '2' },
        { id: '3', label: '3' },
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
      weak: false, // true = brackets at 45 % (API.md: Keypad.weak)
      disabled: false, // true while the hub is cooling down
    },
  },
};
