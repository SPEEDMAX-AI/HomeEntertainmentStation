// Chip - one option of the detail page's season picker (`.chip`, speed.css).
//
// Props
//   label   the season name, e.g. 'Season 1'
//   active  true: the selected season (`.chip.active` - the selected pill)
//
// A season is structure, not an item: the picker is not focusable in frame 21,
// so no brackets or flag live here. Size and padding for the detail page are
// media.css `.seasons .chip`.
export function Chip({ label, active }) {
  return <span className={active ? 'chip active' : 'chip'}>{label}</span>;
}
