// Glyphs of the player family (frames 33, 35, 36), the frames' own inline SVGs.
//
// `media-playback.css` does the drawing: `.ctl > .ico` is 38 px (the large button
// 46 px) with a solid fill, and `.ctl > .ico.line` is the one outline glyph
// (stroke 2.2, round caps and joins). The frames write no width/height on the
// <svg>, so neither do these.

export function BackGlyph() {
  return (
    <svg className="ico line" viewBox="0 0 24 24">
      <path d="M14 5l-7 7 7 7" />
    </svg>
  );
}

export function SeekBackGlyph() {
  return (
    <svg className="ico" viewBox="0 0 24 24">
      <path d="M11 5v14L3 12zM21 5v14l-8-7z" />
    </svg>
  );
}

export function PauseGlyph() {
  return (
    <svg className="ico" viewBox="0 0 24 24">
      <path d="M7 5h4v14H7zM13 5h4v14h-4z" />
    </svg>
  );
}

export function SeekForwardGlyph() {
  return (
    <svg className="ico" viewBox="0 0 24 24">
      <path d="M13 5v14l8-7zM3 5v14l8-7z" />
    </svg>
  );
}

// The glyph ids the session data names -> the element that draws them.
export const PLAYER_GLYPHS = {
  'chevron-left': BackGlyph,
  'seek-back': SeekBackGlyph,
  pause: PauseGlyph,
  'seek-forward': SeekForwardGlyph,
};
