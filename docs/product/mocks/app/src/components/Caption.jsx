// Caption - the review annotation strip along the bottom edge of every frame.
// It is not UI: the light SPEC pill, the frame's numbering, the screen name and
// the reviewer's note. Every frame carries one, so it lives here and not in the
// fixtures' markup.
//
// Props
//   tag   the pill text, 'SPEC' in all 59 frames
//   num   the numbering, e.g. 'v0.1 · 12.0 · 1' (version · PRD section · screen)
//   name  the screen name, e.g. 'Home'
//   note  the reviewer's line - what this frame is for
//
// Everything about how the strip looks is mock.css `.caption`.
export function Caption({ tag = 'SPEC', num, name, note }) {
  return (
    <div className="caption">
      <b>{tag}</b>
      <span className="num">{num}</span>
      <span className="screen-name">{name}</span>
      <em>{note}</em>
    </div>
  );
}
