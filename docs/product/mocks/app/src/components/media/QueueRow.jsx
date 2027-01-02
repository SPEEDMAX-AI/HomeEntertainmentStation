// QueueRow - one track in the now-playing queue panel on 32: name on the left
// (ellipsised), duration on the right in the narrow serif, baseline-aligned,
// 18 px of padding and a hairline divider (media-playback.css `.q-row` /
// `.q-name`, with the last row borderless).
//
// It is deliberately not ListItem (a boxed settings row) and not AlbumTracks'
// `.tl-row` (number column, fixed height, no divider): the queue is its own
// shape in the v0.2 sheet.
//
// Props
//   title     the track name
//   duration  the time as the frame writes it ('4:02')

export function QueueRow({ title, duration }) {
  return (
    <div className="q-row">
      <span className="q-name">{title}</span>
      <span className="val">{duration}</span>
    </div>
  );
}
