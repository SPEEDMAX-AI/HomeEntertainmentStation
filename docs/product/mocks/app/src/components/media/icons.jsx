// The three transport glyphs 32 draws, as components. The geometry is the
// frame's own path data (viewBox 0 0 24 24, filled, no stroke);
// media-playback.css `.ctl > .ico` sizes them (38 px, 46 px inside `.ctl.lg`)
// and fills them with currentColor.
//
// These are the mock set's glyphs, not an icon package: 33/35/36 add their own
// back / 10 s / 30 s glyphs in their family file.

export function PreviousIcon() {
  return (
    <svg className="ico" viewBox="0 0 24 24">
      <path d="M6 5h2.8v14H6zM20 5v14L9 12z" />
    </svg>
  );
}

export function PauseIcon() {
  return (
    <svg className="ico" viewBox="0 0 24 24">
      <path d="M7 5h4v14H7zM13 5h4v14h-4z" />
    </svg>
  );
}

export function NextIcon() {
  return (
    <svg className="ico" viewBox="0 0 24 24">
      <path d="M4 5v14l11-7zM15.6 5h2.8v14h-2.8z" />
    </svg>
  );
}

export const CONTROL_GLYPHS = { previous: PreviousIcon, pause: PauseIcon, next: NextIcon };
