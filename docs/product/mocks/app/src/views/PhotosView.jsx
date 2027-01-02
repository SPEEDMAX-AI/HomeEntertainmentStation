import { Frame } from '../components/Frame.jsx';
import { Screen } from '../components/Screen.jsx';
import { TopBar } from '../components/TopBar.jsx';
import { RowHead } from '../components/RowHead.jsx';
import { PhotoGrid } from '../components/media/PhotoGrid.jsx';

// PhotosView - 30-photos: the top bar, the album's caps kicker, one row head
// (album name, photo count, review pill) and the 3-column photo flow under it.
//
// It reads a fixture's `screen`:
//   variant  extra `.screen` classes ('photos' carries the sheet's row margin)
//   topBar   TopBar props (see TopBar.jsx)
//   kicker   the `.caps` eyebrow above the row ('Photos')
//   row      { title, meta, specTag, items } - RowHead props plus the photo
//            tiles, which are PhotoGrid's props (PhotoGrid.jsx)
//
// The extra sheet (`media-playback`) is linked per frame from the fixture's
// `sheets`; every rule the grid needs is in it.
export default function PhotosView({ frame }) {
  const { screen } = frame;
  const row = screen.row;

  return (
    <Frame caption={frame.caption}>
      <Screen variant={screen.variant}>
        {screen.topBar ? <TopBar {...screen.topBar} /> : null}
        {screen.kicker ? <div className="caps">{screen.kicker}</div> : null}
        <section className="row">
          <RowHead title={row.title} meta={row.meta} specTag={row.specTag} />
          <PhotoGrid items={row.items} />
        </section>
      </Screen>
    </Frame>
  );
}
