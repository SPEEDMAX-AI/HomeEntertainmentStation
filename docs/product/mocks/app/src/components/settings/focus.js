// The pill a focused element draws.
//
// Two shapes are on the tree for the same thing: the design line's ruling for
// this pass writes `focus: true` + `flag` (what batch d's fixtures use), while
// API.md §8 A1 and the home frames write `focus: { id, flag }`. Both are data on
// the element that draws the focus, so read both; an element that is not focused
// draws no pill at all.
export function focusFlag(focus, flag) {
  if (!focus) return null;
  return (typeof focus === 'object' ? focus.flag : flag) ?? null;
}
