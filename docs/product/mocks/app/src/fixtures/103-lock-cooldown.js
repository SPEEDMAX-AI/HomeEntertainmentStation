// v0.2 · 103 Lock screen — cooling down
// Frame: docs/product/mocks/103-lock-cooldown.html, reference pixels: 103-lock-cooldown.png
// Data only: no markup, no class names, no sizes, no colours.
// `view: 'lock'` is my proposed shape name for the lock screens; it follows the
// frozen API when the design line publishes it.
// `0:25` is the frame's sample value; the shell counts down the hub's
// retryAfterMs in real code, so it is data here and not a constant.
export default {
  id: '103-lock-cooldown',
  documentTitle: 'v0.2 · 103 Lock screen — cooling down',
  view: 'lock',
  sheets: ['lock'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 103',
    name: 'Lock screen — cooling down',
    note: 'Five wrong PINs: the hub answers 429 with retryAfterMs and the shell counts it down. The pad is dimmed and does nothing until then.',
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
    // The one line under the dots. tone 'error' is red, text only for now — the
    // missing red `!` is the deferred v0.3 item (R4 #19/#20, E), so the tone is a
    // token here and the icon becomes a one-file addition in LockMessage later.
    message: {
      text: 'Too many tries. Try again in 0:25.',
      tone: 'error',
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
      weak: true, // brackets at 45 %; the Focus flag stays full strength
      disabled: true, // dimmed pad: keys stay on screen, focus still moves, OK does nothing
    },
  },
};

