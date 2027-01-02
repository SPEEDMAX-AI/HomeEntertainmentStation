import { FocusRing } from '../FocusRing.jsx';
import { ThumbTile } from './ThumbTile.jsx';

// PhotoGrid - the album grid on 30: 3 columns of photos, each keeping its own
// aspect ratio, flowing down the page (media-playback.css `.photo-grid` is a
// CSS column flow, not a grid, and mock.css owns nothing here). No text sits
// on a tile; the one focused photo carries the large bracket and the Focus
// pill, and its `z-index: 5` keeps them clear of the next tile.
//
// Each photo's ratio is a class on its `.thumb` box (`.r43` 4:3, `.r32` 3:2,
// `.r169` 16:9). That class also carries the tile-crop offset for that box
// shape, which is why the ratio is fixed data and not a computed style.
//
// Props
//   items   photo tiles: { id, aspect, art, sheetTile?, focus? }
//           aspect  '4:3' | '3:2' | '16:9' (the photo's own ratio)
//           focus   { id, flag } on the focused photo (API.md A1)

const ASPECT = { '4:3': 'r43', '3:2': 'r32', '16:9': 'r169' };

export function PhotoGrid({ items }) {
  return (
    <div className="photo-grid">
      {items.map((item) => (
        <PhotoTile key={item.id} {...item} />
      ))}
    </div>
  );
}

function PhotoTile({ aspect, art, sheetTile, focus }) {
  const box = ASPECT[aspect];
  if (!box) throw new Error(`PhotoTile: unknown aspect '${aspect}'`);

  return (
    <div className={focus ? 'photo focus' : 'photo'} data-focus-id={focus?.id}>
      {focus ? <FocusRing size="lg" /> : null}
      {focus?.flag ? <span className="flag">{focus.flag}</span> : null}
      <div className={`thumb ${box}`}>
        <ThumbTile art={art} sheetTile={sheetTile} />
      </div>
    </div>
  );
}
