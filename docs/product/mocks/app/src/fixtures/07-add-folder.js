// Frame fixture - data only. No markup, no classes, no sizes.
//
// 07-add-folder (v0.1 · 12.0 · 7) - the `Add folder` page: the folders the hub can
// already see, from GET /v1/source-candidates. Names only, no path, no input box,
// no keyboard. OK adds the focused folder and returns to 12.0·7; Back cancels.
//
// The three candidates are ListItem 'picker' rows with focus on the first. `path`
// exists on the wire but never goes on screen - it is only echoed back to
// POST /v1/sources - so the fixture does not carry it. An empty candidate list is
// 07-add-folder-empty (one line, nothing to focus). See DEMAND-c.md G4 for the
// settings-page view this shape needs.
export default {
  id: '07-add-folder',
  documentTitle: '12.0 · 7 Content sources — Add folder',
  view: 'settings-page', // provisional name - see DEMAND-c.md
  caption: {
    tag: 'SPEC',
    num: 'v0.1 · 12.0 · 7',
    name: 'Content sources — Add folder',
    note: 'From GET /v1/source-candidates. Names only, no path, no keyboard. OK adds it and returns to 12.0·7; Back cancels.',
  },
  screen: {
    variant: 'bare',
    topBar: null,
    // The breadcrumb-shaped caps this page carries.
    caps: 'Settings › Content sources',
    title: 'Add folder',
    rows: [
      { variant: 'picker', icon: 'folder', label: 'recordings', focus: true, flag: 'Focus' },
      { variant: 'picker', icon: 'folder', label: 'downloads' },
      { variant: 'picker', icon: 'folder', label: 'series' },
    ],
    hint: 'Folders the hub can already see. Only the folder name is shown; the remote does not type a path. Choosing one adds it to Content sources.',
  },
};
