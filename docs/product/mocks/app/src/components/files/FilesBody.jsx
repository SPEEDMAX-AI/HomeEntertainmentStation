import { Hint } from '../Hint.jsx';
import { PageTitle } from '../PageTitle.jsx';
import { FileListRow } from './FileListRow.jsx';
import './files.css';

// FilesBody - the folder page body: the Files caps, the folder's own name as the
// page title, the one list of folders then files, and the page hint.
//
// The same body is drawn twice: bare inside the screen on 91 (FilesView) and
// inside the dimmed `.behind` layer behind 92's dialog (batch b's underDialog).
// Keeping it here is what lets both share one list; `.behind` pads 148 px where
// `.screen.bare` pads 88 px, so files.css offsets the caps inside `.behind` and
// the title lands on 91's line (the frames' own inline padding, as a rule).
//
// Props (the fixture's `files` screen data)
//   page   { caps, title } - the PageHead lines
//   rows   FileListRow props, in order (API.md: folders first, then files)
//   hint   { text, variant } or omitted (92's behind has no hint)
export function FilesBody({ page, rows = [], hint }) {
  return (
    <div className="files-body">
      <div className="caps">{page.caps}</div>
      <PageTitle title={page.title} />
      <div className="fl-list">
        {rows.map((row, index) => (
          <FileListRow key={row.focus?.id ?? row.label ?? index} {...row} />
        ))}
      </div>
      {hint ? <Hint {...hint} /> : null}
    </div>
  );
}
