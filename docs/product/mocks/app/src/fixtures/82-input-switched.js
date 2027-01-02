// Frame fixture - data only. No markup, no classes, no sizes.
//
// 82: the one static line the box keeps after a successful switch. No top bar, no
// rows, nothing focusable, nothing read back - the TV is showing the real picture.
// Only the caption and the port glyph are shared with 80/81.
//
// The view name `switched` is the one item in this batch that API.md does not list
// (section 3 and 8 A3 have no entry for a bare static notice); raised with the
// design line - see DEMAND-batch-n.md.
export default {
  id: '82-input-switched',
  documentTitle: 'v0.2 · 82 Input switched',
  view: 'switched',
  sheets: ['v02'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 82',
    name: 'Input sources — switched',
    note: 'After a switch the box sits on this one static line: no black screen and no readback — select_input is not actuate. The TV shows the real picture.',
  },
  screen: {
    icon: 'hdmi-port',
    title: 'Switched to PlayStation 5',
    message: 'Press Back to come home',
  },
};
