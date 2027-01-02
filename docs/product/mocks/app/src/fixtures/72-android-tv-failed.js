// Frame fixture - 72-android-tv-failed (v0.2). Data only (API.md §1).
//
// The same device page, dimmed as a whole, under the 12.0·6 error dialog: red
// circled ! and the sentence, one action (Try again), remote Back closes it.
// The copy is the hub's error.title / error.body - the shell places it, it does
// not compose it (design-system/FAILURE-COPY.md: `Can’t reach <device name>`).
//
// `underDialog` view (API.md §8 A3): `screen.behind` is the launcher layer and
// names its own view (72 is the device settings page), `screen.dialog` is a
// `plain` panel - this frame draws no cover. Nothing in the layer is focused:
// behind a dialog there is no ring, no weak and no flag (API.md §2).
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
      // the shipped SettingsView's own data shape, as 70-android-tv-found.js uses it
      screen: {
        variant: 'bare',
        topBar: null,
        page: { kicker: 'Settings › Devices', title: 'Android TV' },
        items: [
          {
            variant: 'dev-row',
            icon: 'tv',
            label: 'Living room TV',
            sub: 'Already known to this box · not connected',
            go: 'Connect',
          },
        ],
      },
    },
    dialog: {
      variant: 'plain',
      icon: 'error',
      title: 'Can’t reach Living room TV',
      body: 'The TV did not answer on this network. Check that it is switched on and on the same network as this box.',
      action: { label: 'Try again', flag: 'Focus' },
    },
  },
};
