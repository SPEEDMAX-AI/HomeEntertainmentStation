// v0.2 · 102 Lock screen — wrong PIN
// Frame: docs/product/mocks/102-lock-wrong.html, reference pixels: 102-lock-wrong.png
// Data only. Caption strings are verbatim from the frame; no markup, no class names.

export default {
  id: '102-lock-wrong',

  caption: {
    pill: 'SPEC',
    num: 'v0.2 · 102',
    screenName: 'Lock screen — wrong PIN',
    note: '401 from the hub: the dots clear, one red line says what happened, and the pad stays usable for the next try.',
  },

  // Lock screen: no top bar, the heavier lock veil, one centred column.
  screen: 'lock',

  brand: 'Station', // drawn uppercase (STATION) by the wordmark
  clock: '21:15', // pinned value; the dot colon is the clock's own presentation

  pin: {
    length: 4,
    filled: 0,
  },

  // The one line under the dots. tone: 'info' | 'error' — red, text only (no icon).
  message: {
    text: 'That PIN was not right. Try again.',
    tone: 'error',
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
    focus: '1',
    focusEmphasis: 'full', // 'full' | 'weak' (weak = brackets at 45 %)
    disabled: false, // true while the hub is cooling down
  },
};
