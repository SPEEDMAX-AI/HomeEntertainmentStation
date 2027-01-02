import { ThumbTile } from './ThumbTile.jsx';

// Cover - the now-playing page's 440x440 hero sleeve on 32. Its box is
// media-playback.css `.np-cover` (radius, surface, the -10.2% tile-crop offset
// for this box shape); the artwork is the same ThumbTile the focused album
// card on 31 uses.
//
// Props
//   art        asset path tail (assets.js)
//   sheetTile  column 0-5 of the wallpaper sheet

export function Cover({ art, sheetTile }) {
  return (
    <div className="np-cover">
      <ThumbTile art={art} sheetTile={sheetTile} />
    </div>
  );
}
