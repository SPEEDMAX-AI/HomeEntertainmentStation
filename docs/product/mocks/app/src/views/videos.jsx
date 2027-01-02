import { Frame } from '../components/Frame.jsx';
import { Screen } from '../components/Screen.jsx';
import { TopBar } from '../components/TopBar.jsx';
import { RowHead } from '../components/RowHead.jsx';
import { VideoRow } from '../components/detail/VideoRow.jsx';

// VideoListView - the `videos` view (frame 22, v0.2 · 12.0 · 14 Videos): the
// personal-videos row's own view. Top bar, a row head with the hub's count, and
// the list of video rows (`.vlist` / `.vrow`), one of them focused.
//
// It reads a fixture's `screen`:
//   variant  extra `.screen` classes (see Screen.jsx)
//   topBar   TopBar props
//   rows     [{ title, meta, specTag, container, items }] - `items` are
//            VideoRow props (see components/detail/VideoRow.jsx); `container`
//            is the list class, 'vlist' on this frame
//
// The row geometry, the list gap and the thumb crop are media.css `.vlist` /
// `.vrow` / `.vthumb`; this family ships no CSS of its own. Registered in
// `src/views/index.js` as `videos` (API.md §9).
export function VideoListView({ frame }) {
  const { screen } = frame;
  return (
    <Frame caption={frame.caption}>
      <Screen variant={screen.variant}>
        {screen.topBar ? <TopBar {...screen.topBar} /> : null}
        {(screen.rows ?? []).map((row, index) => (
          <section className="row" key={row.id ?? row.title ?? index}>
            <RowHead title={row.title} meta={row.meta} stale={row.stale} specTag={row.specTag} />
            <div className={row.container ?? 'vlist'}>
              {(row.items ?? []).map((item, itemIndex) => (
                <VideoRow key={item.id ?? `${row.title}-${itemIndex}`} {...item} />
              ))}
            </div>
          </section>
        ))}
      </Screen>
    </Frame>
  );
}
