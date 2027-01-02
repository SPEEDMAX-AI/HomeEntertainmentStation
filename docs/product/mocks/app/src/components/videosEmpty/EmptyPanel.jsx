import { FocusRing } from '../FocusRing.jsx';

// EmptyPanel - the empty state of a folder that is connected but has nothing in
// it (12.0 · 14 Videos empty): one centred panel, the folder's sentence and
// nothing else - no body, no hint, no action. EntryCard is the other empty
// panel, the one a box with no content source shows, and it carries the add
// action; this one has no action to offer, so it draws the inert pill instead
// of a focus flag and keeps the smaller half-strength brackets.
//
// Props
//   title     the panel's one sentence, e.g. 'No videos in this folder yet.'
//   focus     { id } - the panel takes focus; there is no `flag`, because the
//             frame has no action to name
//   weak      true: the smaller half-strength brackets (.weak on speed.css `.bk`)
//   inertTag  the pill in the panel's top-right, e.g. 'Focus · no action defined
//             yet' - the same spec mark Card draws over a non-runnable tile
//
// Everything else is CSS: the 800 px `.empty` area and the panel's padding and
// 64 px title are mock.css, and the receiving frame's own width and title size
// are its sheet (media.css `.videos-empty .entry`).
export function EmptyPanel({ title, focus, weak, inertTag }) {
  const className = ['entry', 't-panel', focus && 'focus', weak && 'weak']
    .filter(Boolean)
    .join(' ');

  return (
    <div className="empty">
      <div className={className} data-focus-id={focus?.id}>
        {focus ? <FocusRing size={weak ? 'sm' : 'lg'} /> : null}
        {inertTag ? <span className="inert-tag">{inertTag}</span> : null}
        <h1>{title}</h1>
      </div>
    </div>
  );
}
