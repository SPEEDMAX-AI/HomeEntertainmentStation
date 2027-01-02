import { Chip } from '../detail/Chip.jsx';

// Genres - the game detail page's genre row: a caps label and one of the detail
// family's Chips per genre, in the pill shape the season picker already uses
// (media.css `.seasons .chip`, reused here as `.game-genres .chip`).
//
// Props
//   genres  the game's genres, e.g. ['Action', 'Adventure']
//   label   the caps line before the chips, 'Genres'
//
// A genre is a fact about the game, not a picker: no chip is active and the row
// takes no focus. The row's own box and spacing are src/css/games.css.
export function Genres({ genres = [], label = 'Genres' }) {
  if (!genres.length) return null;

  return (
    <div className="game-genres">
      <span className="caps">{label}</span>
      {genres.map((genre) => <Chip key={genre} label={genre} />)}
    </div>
  );
}
