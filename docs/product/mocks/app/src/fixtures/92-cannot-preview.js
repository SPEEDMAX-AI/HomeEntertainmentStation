// Frame fixture - data only. No markup, no classes, no sizes.
//
// 92: the cannot-preview dialog over the dimmed folder page of 91 - the same five
// rows, no hint, and no ring, weak mark or pill behind the dialog.
//
// `behind` names its own view (`files`) and carries that view's data; `dialog` is
// Dialog's props with variant 'plain' - no cover, icon 'error'. Landing the behind
// page at 91's y-position is the view's job, never fixture data (API.md A2/A4).
export default {
  id: '92-cannot-preview',
  documentTitle: 'v0.2 · 92 Cannot preview',
  view: 'underDialog',
  sheets: ['v02'],
  caption: {
    tag: 'SPEC',
    num: 'v0.2 · 92',
    name: 'Files — cannot preview',
    note: 'PRD 13.2: a file this box cannot preview is told plainly — the 12.0·6 dialog, one sentence, focus on Back. Nothing is opened.',
  },
  screen: {
    behind: {
      view: 'files',
      page: { caps: 'Files', title: 'USB drive' },
      rows: [
        { icon: 'folder', label: 'Holiday 2024', go: '›' },
        { icon: 'folder', label: 'Old backups', go: '›' },
        { icon: 'file', label: 'beach clip.mp4', go: '›' },
        { icon: 'file', label: 'DSC_0142.JPG', go: '›' },
        { icon: 'file', label: 'Backup.7z', inert: true, state: 'Can’t preview' },
      ],
    },
    dialog: {
      variant: 'plain',
      icon: 'error',
      title: 'Can’t preview this file',
      body: 'Backup.7z is an archive. This box has no viewer for it, so there is nothing to open here.',
      action: { label: 'Back', focus: { id: 'dialog:back', flag: 'Focus' } },
    },
  },
};

