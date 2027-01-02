// v0.2 · 101 Lock screen — three digits in
// Frame: docs/product/mocks/101-lock-typed.html, reference pixels: 101-lock-typed.png
// Data only. Caption strings are verbatim from the frame; no markup, no class names.

export default {
  id: '101-lock-typed',

  caption: {
    pill: 'SPEC',
    num: 'v0.2 · 101',
    screenName: 'Lock screen — three digits in',
    note: "Three dots filled. OK on the pad submits (the remote's OK does the same); delete takes one digit back.",
  },

  // Lock screen: no top bar, the heavier lock veil, one centred column.
  screen: 'lock',

  brand: 'Station', // drawn uppercase (STATION) by the wordmark
  clock: '21:15', // pinned value; the dot colon is the clock's own presentation

  pin: {
    length: 4,
    filled: 3,
  },

  // The one line under the dots. tone: 'info' | 'error'.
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
      { id: '9', label: '9' },
      { id: 'back', label: '⌫', kind: 'delete' },
      { id: '0', label: '0' },
      { id: 'ok', label: 'OK', kind: 'confirm' },
    ],
    focus: '9',
    focusEmphasis: 'full', // 'full' | 'weak' (weak = brackets at 45 %)
    disabled: false, // true while the hub is cooling down
  },
};
