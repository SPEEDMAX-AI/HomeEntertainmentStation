// Frame fixture - data only. No markup, no class names, no colour, no font size, no radius.
//
// 07-add-folder-empty (v0.1 · 12.0 · 7): the Add folder page when the hub offers
// no folders. One line, no box, no button, nothing to focus.
//
// Frozen API (API.md §3, §4, §8/A3, A4): the `settings` view - `bare` screen,
// `page: { kicker, title }` (PageHead), `items`, `hint` (strings, as batch c's
// settings fixtures write them). This frame has no items and no focus: nothing to
// reach. Its one line is `.empty-line` (`No folders to add yet.`), which the
// settings view on the tip does not draw yet - see DEMAND-batch-d.md, O4.
export default {
  id: '07-add-folder-empty',
  documentTitle: '12.0 · 7 Content sources — Add folder (empty)',
  view: 'settings',
  caption: {
    tag: 'SPEC',
    num: 'v0.1 · 12.0 · 7',
    name: 'Content sources — Add folder, empty',
    note: 'The hub offers no folders: one line, no box, no button, nothing to focus. Back returns to 12.0·7.',
  },
  screen: {
    variant: 'bare',
    topBar: null,
    page: { kicker: 'Settings › Content sources', title: 'Add folder' },
    // no items: the page has nothing to reach
    emptyLine: 'No folders to add yet.',
    hint: 'No path field and no keyboard: without a folder the hub can see, this page has nothing to choose.',
  },
};
