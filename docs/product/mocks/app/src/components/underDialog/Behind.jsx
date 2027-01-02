import { TopBar } from '../TopBar.jsx';
import { Row } from '../Row.jsx';
import { FilesBody } from '../files/FilesBody.jsx';
import { PageHead } from '../settings/PageHead.jsx';
import { SetRow } from '../settings/SetRow.jsx';
import './underDialog.css';

// Behind - the launcher layer a dialog is drawn over: mock.css `.behind`, which
// is also where the dim lives (`filter: brightness(0.42)` on the whole layer, so
// the panel's backdrop-filter samples dimmed pixels - never a scrim, never
// opacity, API.md §2). A layer behind an overlay draws no focus of its own.
//
// Props
//   layer   the fixture's `screen.behind`. Three shapes, picked by `view`:
//             (none)      a launcher: TopBar + Row, the shared components (06,
//                         52, 61, 81)
//             'files'     91's folder page: the files family's FilesBody (92)
//             'settings'  a settings page: PageHead + SetRow (72's Devices page)
//
// The two page behinds are the bodies their own views draw, not copies: files
// /FilesBody.jsx says in as many words that underDialog renders it for 92, and
// the settings rows are the settings family's SetRow. Each body keeps the caps
// offset it needs inside `.behind` (files.css for 92, underDialog.css here for
// 72), so the page behind the dialog lands where it lands on its own page.
//
// Nothing here decides colour, type or geometry: `.behind`, `.caps`,
// `.page-title`, `.set-row`, `.fl-list` / `.fl-row` and `.state` are mock.css and
// the v0.2 sheets the frame already links.
export function Behind({ layer }) {
  return (
    <div className="behind">
      {layer.view === 'files' ? (
        <FilesBody page={layer.page} rows={layer.rows} hint={layer.hint} />
      ) : layer.view === 'settings' ? (
        <SettingsBehind page={layer.page} rows={layer.rows} />
      ) : (
        <>
          {layer.topBar ? <TopBar {...layer.topBar} /> : null}
          {(layer.rows ?? []).map((row, index) => <Row key={row.title ?? index} {...row} />)}
        </>
      )}
    </div>
  );
}

// 72-android-tv-failed: the Devices page the dialog was opened from. The frame
// draws the same PageHead and one device row as 70-android-tv-found, dimmed.
function SettingsBehind({ page, rows = [] }) {
  return (
    <div className="behind-settings">
      <PageHead kicker={page.kicker} title={page.title} />
      {rows.map((row, index) => <SetRow key={row.label ?? index} {...row} />)}
    </div>
  );
}
