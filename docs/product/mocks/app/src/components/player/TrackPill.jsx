// TrackPill - the capsule on the control bar that opens one track list
// (frames 33, 35, 36; the frames' `.chip.pl-chip`).
//
// Props
//   track   the track list the pill opens: { heading, options } - its caption is
//           `${heading} · ${selected option}`, so the text lives in tracks[] only
//
// The pill's type size, padding and colour are media-playback.css `.pl-chip`;
// the 18 px gap and the 34 px offset from the transport are `.pl-tracks`.
export function TrackPill({ track }) {
  const selected = track.options.find((option) => option.selected);
  // one text node, exactly as the frame writes it: splitting the caption around
  // the separator drops the kerning between `·` and the label
  const caption = `${track.heading} · ${selected.label}`;

  return <span className="chip pl-chip">{caption}</span>;
}
