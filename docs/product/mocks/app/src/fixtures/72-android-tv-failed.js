// Frame fixture - data only. No markup, no classes, no colour, no font size, no
// radius.
//
// v0.2 · 72 Android TV is unreachable: the TV did not answer, so the same dialog
// as 12.0·6 stands over the Devices page it was opened from - icon and text, one
// action, Back closes it. Its row disappears from Home; the rest is untouched.
//
// The behind is a settings page, not a row of cards (API.md A3): the same
// PageHead and device SetRow 70-android-tv-found draws, dimmed. The payload is
// the settings family's own prop names (page.kicker, row.variant 'dev-row',
// row.go) because components/underDialog/Behind.jsx renders their components.
//
// 72 is `plain` - no cover (A3 corrects §3 on this frame).
export default {
  id: '72-android-tv-failed',
  documentTitle: 'v0.2 · 72 Android TV unreachable',
  view: 'underDialog',
  sheets: ['v02'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 72',
    name: 'Android TV — cannot reach the TV',
    note: 'The TV did not answer. Same dialog as 12.0·6: icon and text, one action, Back closes it. Its row disappears from Home; the rest is untouched.',
  },
  screen: {
    behind: {
      view: 'settings',
      dimmed: true,
      page: { kicker: 'Settings › Devices', title: 'Android TV' },
      rows: [
        { variant: 'dev-row', icon: 'tv', label: 'Living room TV', sub: 'Already known to this box · not connected', go: 'Connect' },
      ],
    },
    dialog: {
      variant: 'plain',
      icon: 'error',
      title: 'Can’t reach Living room TV',
      body: 'The TV did not answer on this network. Check that it is switched on and on the same network as this box.',
      action: { label: 'Try again', focus: { id: 'dialog:try-again', flag: 'Focus' } },
    },
  },
};
