import { asset } from '../../assets.js';
import { FocusRing } from '../FocusRing.jsx';

// AlbumTracks - an album's sleeve, its head and its track list (frame 34).
//
// Props
//   caps       the kicker above the title, e.g. 'Album' (`.caps`)
//   title      the album name (`.page-title`)
//   subtitle   the one line under it: artist · year · tracks · running time
//   cover      { art, tile } - the sleeve: an asset tail plus the tile column
//              of the 6x2 wallpaper sheet it crops (`.tilecrop`, `--tx`)
//   tracks     [{ id, number, title, duration, current, tag, focus, flag }]
//
// The sleeve's 300×300 box, the 44 px gap, the 68 px row, the 40 px ordinal,
// the serif duration and the bottom hairline are media-playback.css `.tl` /
// `.tl-art` / `.tl-body` / `.tl-row`; the tile crop's scale(6) and origin are
// `.tilecrop` there too, so the crop needs no numbers here.
export function AlbumTracks({ caps, title, subtitle, cover, tracks }) {
  return (
    <div className="tl">
      <div className="tl-art">
        <img className="tilecrop" style={{ '--tx': cover.tile }} src={asset(cover.art)} alt="" />
      </div>
      <div className="tl-body">
        <div className="caps">{caps}</div>
        <h1 className="page-title">{title}</h1>
        <div className="np-artist">{subtitle}</div>
        <div className="tl-rows">
          {tracks.map((track) => {
            const className = ['tl-row', track.current && 'current', track.focus && 'focus']
              .filter(Boolean)
              .join(' ');

            return (
              <div key={track.id} className={className}>
                {track.focus ? <FocusRing size="sm" /> : null}
                {track.flag ? <span className="flag">{track.flag}</span> : null}
                <span className="n">{track.number}</span>
                {track.title}
                <span className="val">{track.duration}</span>
                {track.tag ? <span className="spec-tag">{track.tag}</span> : null}
              </div>
            );
          })}
        </div>
      </div>
    </div>
  );
}
