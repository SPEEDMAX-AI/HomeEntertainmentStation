// This family's glyphs, copied from the frames' own inline SVG so the path data
// and the per-glyph caps/joins match (API.md §9): the TV of 72's Devices row and
// the folder and document of 92's file list. `ErrorIcon` is not here - it is
// already in the shared components/icons.jsx and is imported from there.

// 72-android-tv-failed: .set-row.dev-row .row-ico
export function TvIcon() {
  return (
    <svg className="row-ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
      <rect x="2.5" y="5" width="19" height="12.5" rx="2" />
      <path d="M8.5 20.5h7M12 17.5v3" />
    </svg>
  );
}

// 92-cannot-preview: .fl-row .row-ico, a folder
export function FolderIcon() {
  return (
    <svg className="row-ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.7" strokeLinecap="round" strokeLinejoin="round">
      <path d="M3 7h7l2 3h9v9H3z" />
    </svg>
  );
}

// 92-cannot-preview: .fl-row .row-ico, a file
export function FileIcon() {
  return (
    <svg className="row-ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.7" strokeLinecap="round" strokeLinejoin="round">
      <path d="M6 3h8l4 4v14H6z" />
      <path d="M14 3v4h4" />
    </svg>
  );
}

export const UNDER_DIALOG_ICONS = { tv: TvIcon, folder: FolderIcon, file: FileIcon };
