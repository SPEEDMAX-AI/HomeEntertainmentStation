// Frame fixture - data only. No markup, no classes, no sizes.
//
// 70-android-tv-found (v0.2 · 70) - a device already known to this box: no
// address to type on the TV and no pairing code in v0.2. The row is the `dev-row`
// variant (its `go` holds the word `Connect`, not a chevron), and its hint is the
// `dev-hint` one, which is why the frame links v02.css.
export default {
  id: '70-android-tv-found',
  documentTitle: 'v0.2 · 70 Android TV found',
  view: 'settings',
  sheets: ['v02'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 70',
    name: 'Android TV — found',
    note: 'Known to this box (hub.toml devices), not connected: no address typed here, no pairing in v0.2. OK connects; nothing here is an app icon.',
  },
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
        focus: true,
        flag: 'Focus',
      },
    ],
    hint: {
      text: 'The device is set up on the hub (mDNS discovery is best-effort in v0.2), so there is no address to type on the TV and no pairing code. A connected TV adds its watch-next items to Home as a row, not as an app grid.',
      variant: 'dev-hint',
    },
  },
};
