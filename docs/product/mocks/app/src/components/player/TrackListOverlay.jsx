import { FocusRing } from '../FocusRing.jsx';

// TrackListOverlay - the list the Subtitles or Audio pill opens over the bar
// (frames 35, 36; the frames' `.pl-list.t-panel`): one option per row, the
// current choice marked with the accent dot, focus in the list.
//
// Props
//   heading   the list's own label, e.g. 'Subtitles' / 'Audio' (`.caps`)
//   options   [{ id, label, selected, focus, flag }] in order
//
// The panel's place (left 88, bottom 470, 460 wide), its blur and border, the
// row's 64 px height, the 4 px row gap, the `--quiet-hover` focus background and
// the accent dot's 12 px gap are media-playback.css `.pl-list` / `.pl-opt`.
export function TrackListOverlay({ heading, options }) {
  return (
    <aside className="pl-list t-panel">
      <span className="caps">{heading}</span>
      {options.map((option) => {
        const className = ['pl-opt', option.selected && 'on', option.focus && 'focus']
          .filter(Boolean)
          .join(' ');

        return (
          <div key={option.id} className={className}>
            {option.focus ? <FocusRing size="sm" /> : null}
            {option.selected ? <span className="accent-dot" /> : null}
            {option.label}
            {option.flag ? <span className="flag">{option.flag}</span> : null}
          </div>
        );
      })}
    </aside>
  );
}
