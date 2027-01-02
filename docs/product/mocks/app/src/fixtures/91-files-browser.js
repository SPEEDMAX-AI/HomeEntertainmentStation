// Frame fixture - data only. No markup, no classes, no sizes.
//
// 91: the folder contents page - a bare screen (no top bar), the Files caps, the
// folder's own name as the page title, one list of folders first then files. Every
// row that can be opened carries the chevron; the one file this box cannot preview
// keeps its place, dims and shows the hub's reason instead (state + weak mark).
//
// Rows are FileListRow data (API.md sections 4 and 8: `files` view is pass 3):
// icon, label, go, focus, flag, inert, state, brackets, weak.
// 91 is a BARE screen - no top bar (the `files` line in API.md section 3 says
// "top bar"; raised with the design line, see DEMAND-batch-n.md).
export default {
  id: '91-files-browser',
  documentTitle: 'v0.2 · 91 Files browser',
  view: 'files',
  sheets: ['v02'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 91',
    name: 'Files — folder contents',
    note: 'GET /v1/items/<id>/children: folders first, then files, each with its own name. OK opens a folder or previews a file; one this box cannot preview says so on the row.',
  },
  screen: {
    variant: 'bare',
    page: { caps: 'Files', title: 'USB drive' },
    rows: [
      { icon: 'folder', label: 'Holiday 2024', go: '›', focus: true, flag: 'Focus · OK opens' },
      { icon: 'folder', label: 'Old backups', go: '›' },
      { icon: 'file', label: 'beach clip.mp4', go: '›' },
      { icon: 'file', label: 'DSC_0142.JPG', go: '›' },
      { icon: 'file', label: 'Backup.7z', inert: true, brackets: true, weak: true, state: 'Can’t preview' },
    ],
    hint: {
      text: 'One list for folders and files: OK on a folder opens it, OK on a file previews it, and OK on the row marked Can’t preview says why (12.0·6 pattern) instead of doing nothing.',
      variant: 'fl-hint',
    },
  },
};
