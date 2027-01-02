// Frame fixture - data only. No markup, no classes, no sizes.
//
// 13-plugins (v0.1 · 12.0 · 13) - one sample plugin in v0.1. The focus ring is on
// the switch, not on the row: `control` carries the focus, so the row itself has
// no focus. Turning it off makes 12.0·9 the 12.0·10 home.
export default {
  id: '13-plugins',
  documentTitle: 'Plugins',
  view: 'settings',
  sheets: [],
  caption: {
    tag: 'SPEC',
    num: 'v0.1 · 12.0 · 13',
    name: 'Plugins',
    note: 'One sample plugin in v0.1. Turning it off removes its tab and its widget — 12.0·9 becomes 12.0·10. Only plugins may add a tab or a widget.',
  },
  screen: {
    variant: 'bare',
    topBar: null,
    page: { kicker: 'Menu › Settings › Plugins', title: 'Plugins' },
    items: [
      {
        variant: 'set-row',
        icon: 'plug',
        label: 'Reminders',
        sub: 'Adds one tab and one widget to the home screen',
        control: { kind: 'switch', on: true, focus: true, flag: 'Focus' },
      },
    ],
    hint: 'Turning a plugin off removes its tab from the top bar and its widget from the home screen. Nothing else on the home screen depends on it.',
  },
};
