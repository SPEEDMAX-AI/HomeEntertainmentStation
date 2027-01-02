// v0.2 · 103 Lock screen — cooling down
// Frame: docs/product/mocks/103-lock-cooldown.html, reference pixels: 103-lock-cooldown.png
// Data only. Caption strings are verbatim from the frame; no markup, no class names.
// `0:25` is the frame's sample value; the shell counts down the hub's retryAfterMs in real code.

export default {
  id: '103-lock-cooldown',

  caption: {
    pill: 'SPEC',
    num: 'v0.2 · 103',
    screenName: 'Lock screen — cooling down',
    note: 'Five wrong PINs: the hub answers 429 with retryAfterMs and the shell counts it down. The pad is dimmed and does nothing until then.',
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
    text: 'Too many tries. Try again in 0:25.',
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
    focusEmphasis: 'weak', // brackets at 45 %; the Focus flag stays full strength
    disabled: true, // dimmed pad: keys stay on screen, focus still moves, OK does nothing
  },
};
