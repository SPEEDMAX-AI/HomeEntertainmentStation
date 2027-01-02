// Frame fixture - data only. No markup, no classes, no sizes.
//
// 14-apps (v0.1 · 12.0 · 14) - the hidden apps entry (F-09): names only, no
// icons, no chevron. The rows take focus but the confirm key does nothing in
// v0.1, so the focused row takes the smaller half-strength bracket (`weak`) and
// the flag says so instead of promising an action. Names come from hub config;
// Browser and Files are the frame's examples.
export default {
  id: '14-apps',
  documentTitle: 'Apps',
  view: 'settings',
  sheets: [],
  caption: {
    tag: 'SPEC',
    num: 'v0.1 · 12.0 · 14',
    name: 'Apps',
    note: 'The hidden entry (F-09): names only, no icons. Names come from hub config; Browser and Files are examples. OK does nothing here in v0.1.',
  },
  screen: {
    variant: 'bare',
    topBar: null,
    page: { kicker: 'Menu › Settings › Apps', title: 'Apps' },
    items: [
      {
        variant: 'set-row',
        idle: true,
        weak: true,
        label: 'Browser',
        focus: true,
        flag: 'Focus · OK does nothing',
      },
      { variant: 'set-row', idle: true, label: 'Files' },
    ],
    hint: "Names come from the hub's config. In v0.1 the confirm key does not open anything here, and the home screen stays content rows with no app tiles. With no apps configured the page shows one line: No apps listed yet.",
  },
};
