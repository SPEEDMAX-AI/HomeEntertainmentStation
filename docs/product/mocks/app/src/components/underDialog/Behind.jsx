import { TopBar } from '../TopBar.jsx';
import { Row } from '../Row.jsx';
import { UNDER_DIALOG_ICONS } from './icons.jsx';

// Behind - the launcher layer a dialog is drawn over: mock.css `.behind`, which
// is also where the dim lives (`filter: brightness(0.42)` on the whole layer, so
// the panel's backdrop-filter samples dimmed pixels - never a scrim, never
// opacity, API.md §2). A layer behind an overlay draws no focus of its own.
//
// Props
//   layer   the fixture's `screen.behind`:
//             topBar, rows     - a launcher: TopBar + Row, the shared components
//             page, rows       - a page behind (72's Devices, 92's file list);
//                                `page` is { caps, title } and each row names its
//                                own shape in `kind`
//
// 72 and 92 are the two frames whose behind is not rows. API.md A3 says that
// layer names its view; until a view resolver is shared (the cycle through
// views/index.js is the writer's call - see DEMAND-batch-b.md), this family
// renders those two pages from the fixture's layer data itself, so the frame is
// still one fixture and one view.
//
// Nothing here decides colour, type or geometry: `.behind`, `.caps`,
// `.page-title`, `.set-row`, `.fl-list` / `.fl-row` and `.state` are mock.css and
// the v0.2 sheets the frame already links. The one number is the 60 px the two
// page frames put on their caps strip as an inline style; it belongs in this
// family's stylesheet once `src/css/*.css` is globbed.
export function Behind({ layer }) {
  return (
    <div className="behind">
      {layer.page ? <PageBehind layer={layer} /> : (
        <>
          {layer.topBar ? <TopBar {...layer.topBar} /> : null}
          {(layer.rows ?? []).map((row, index) => <Row key={row.title ?? index} {...row} />)}
        </>
      )}
    </div>
  );
}

function PageBehind({ layer }) {
  return (
    <>
      <div className="caps" style={{ paddingTop: 60 }}>{layer.page.caps}</div>
      <h1 className="page-title">{layer.page.title}</h1>
      {layer.rows.some((row) => row.kind === 'file' || row.kind === 'folder')
        ? <FileList rows={layer.rows} />
        : layer.rows.map((row, index) => <DeviceRow key={index} {...row} />)}
    </>
  );
}

// 72-android-tv-failed: one `.set-row` device entry that the box already knows.
function DeviceRow({ icon, label, sub, action }) {
  const Icon = UNDER_DIALOG_ICONS[icon];
  return (
    <div className="set-row dev-row">
      {Icon ? <Icon /> : null}
      <div>{label}{sub ? <div className="sub">{sub}</div> : null}</div>
      {action ? <span className="go">{action}</span> : null}
    </div>
  );
}

// 92-cannot-preview: the folder's children, folders first, then files. A row the
// box cannot preview dims and carries the reason instead of the chevron.
function FileList({ rows }) {
  return (
    <div className="fl-list">
      {rows.map((row, index) => {
        const Icon = UNDER_DIALOG_ICONS[row.kind];
        return (
          <div key={index} className={row.inert ? 'fl-row inert' : 'fl-row'}>
            {Icon ? <Icon /> : null}
            <div>{row.label}</div>
            {row.state ? <span className="state">{row.state}</span> : <span className="go">{row.action}</span>}
          </div>
        );
      })}
    </div>
  );
}
