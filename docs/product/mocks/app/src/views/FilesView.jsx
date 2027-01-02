import { Frame } from '../components/Frame.jsx';
import { Screen } from '../components/Screen.jsx';
import { FilesBody } from '../components/files/FilesBody.jsx';

// FilesView - the folder contents page: a BARE screen (no top bar), the Files
// caps, the folder's own name as the page title, one list of folders then files,
// and the page hint. 91-files-browser draws it.
//
// It reads a fixture's `screen` (the `files` view data):
//   variant   Screen variant - 'bare' on 91 (the frames' own word; no top bar)
//   page      { caps, title } - the PageHead lines
//   rows      FileListRow props, in order (see components/files/FileListRow.jsx)
//   hint      { text, variant } - the line under the list ('fl-hint' on 91)
//
// 92's behind is the same body inside the dimmed launcher layer: underDialog
// (batch b) renders <FilesBody> for `behind.view === 'files'`, not this view.
export function FilesView({ frame }) {
  const { screen } = frame;
  return (
    <Frame caption={frame.caption}>
      <Screen variant={screen.variant}>
        <FilesBody page={screen.page} rows={screen.rows} hint={screen.hint} />
      </Screen>
    </Frame>
  );
}
