import { Fragment } from 'react';

// StudioLine - the game detail page's developer / publisher line, the one line a
// game page puts under the meta row (`.game-studio`, src/css/games.css).
//
// Props
//   developer  the studio that made the game, e.g. 'Harbor Works'
//   publisher  the studio that ships it, e.g. 'Station Publishing'
//
// The two are labelled because on a game page they are two different facts, and a
// bare 'A · B' would read like another meta list. The line is display only: no
// brackets, no flag, nothing focusable (frame 62 is read-only this phase).
//
// Type, colour and spacing are src/css/games.css, so the line's look is one edit
// and no other frame's sheet carries it.
export function StudioLine({ developer, publisher }) {
  const facts = [
    developer ? { key: 'Developer', value: developer } : null,
    publisher ? { key: 'Publisher', value: publisher } : null,
  ].filter(Boolean);

  return (
    <div className="game-studio">
      {facts.map((fact, index) => (
        <Fragment key={fact.key}>
          {index > 0 ? <span className="sep">·</span> : null}
          <span className="k">{fact.key}</span>
          {fact.value}
        </Fragment>
      ))}
    </div>
  );
}
