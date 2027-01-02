import { ChoiceTile } from './ChoiceTile.jsx';
import { Hint } from '../Hint.jsx';

// ChoiceGroup - one headed group of swatch tiles on 08-appearance: the group
// title, the row of tiles, and the hint line under them.
//
// Props (a group in 08-appearance.js `screen.items`)
//   title  the group's heading, e.g. 'Theme'
//   items  ChoiceTile props, one per tile (see ChoiceTile.jsx)
//   hint   { text } - the line under the tiles; both wallpaper and icons carry
//          one, the theme group does not
//
// The entry also carries `kind: 'group'` and an `id`; the view already knows
// these entries are groups, and `id` is only the render key.
//
// The hint sits INSIDE `.group`, after `.choices`: `.group`'s top margin and
// `.hint`'s own margin both count, so it cannot be lifted out to the page.
// It is the shared Hint (text + optional variant); the base `.hint` line is
// mock.css, and neither of 08's two hints carries a variant.
export function ChoiceGroup({ title, items, hint }) {
  return (
    <div className="group">
      <h3>{title}</h3>
      <div className="choices">
        {items.map((tile) => <ChoiceTile key={tile.id} {...tile} />)}
      </div>
      {hint ? <Hint {...hint} /> : null}
    </div>
  );
}
