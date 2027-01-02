import { asset } from '../../assets.js';

// ThumbTile - the artwork image for the v0.2 media screens (30, 31, 32). The
// repo has no photo or album-cover assets: a stand-in picture is one tile of an
// existing 6x2 wallpaper sheet, cut out by media-playback.css `.tilecrop`.
// `--tx` picks the tile column (0-5, counting from the sheet's top row); the
// sheet is scaled 6x about that corner, so the box crops it the way
// `object-fit: cover` crops a photograph. A photo that is a real photograph
// (city.jpg, lake.jpg) has no `sheetTile` and just covers its box.
//
// The vertical offset (`--cy`) is deliberately NOT chosen here: each box shape
// gets its own value from the sheet the frame links - `.r43/.r32/.r169` for the
// photo tiles, `.screen.music .art, .np-cover` for the sleeves, the artist box
// and the now-playing cover. The 300x156 artist art keeps the square -10.2%
// offset, so deriving the value from the box ratio would move those thumbnails.
//
// Props
//   art        asset path tail (assets.js), e.g. 'wallpapers/mixed-4.jpg'
//   sheetTile  column 0-5 of the 6x2 wallpaper sheet, or absent for a photo
//              that is its own picture

export function ThumbTile({ art, sheetTile }) {
  if (sheetTile == null) return <img src={asset(art)} alt="" />;
  return <img className="tilecrop" style={{ '--tx': sheetTile }} src={asset(art)} alt="" />;
}
