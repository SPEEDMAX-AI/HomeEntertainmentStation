import { RowsView } from './RowsView.jsx';

// The frame shapes a fixture can name in `view`. One entry per repeated shape,
// not per frame: twelve frames draw `rows`.
//
// A shape that is not here yet is a shared-layer decision - the fixtures stay
// data, so a frame that draws something new needs a view (and maybe a component
// prop), which is asked for rather than forked.
export const VIEWS = {
  rows: RowsView,
};
