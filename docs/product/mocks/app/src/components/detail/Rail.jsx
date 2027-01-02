import { VersionRow } from './VersionRow.jsx';

// Rail - the detail page's read-only side panel: `.rail .t-panel`, a caps
// heading with its review pill, and an ordered list of blocks.
//
// Props
//   heading  the caps line, e.g. 'Versions'
//   specTag  the review pill in the heading flow, e.g. 'Focus a version · OK plays it'
//   blocks   in on-screen order: { kind: 'note', text } or
//            { kind: 'versions', items: [VersionRow props] } - the notes
//            straddle the version list, so the order is the fixture's
//
// Nothing on the rail is focusable in v0.2 (V0.2-WIRE §7: tracks belong to a
// playback session and are never listed here). Panel, padding and type are
// speed.css `.t-panel` + media.css `.rail` / `.rail-note`.
export function Rail({ heading, specTag, blocks = [] }) {
  return (
    <aside className="rail t-panel">
      <div className="caps">
        {heading}
        {specTag ? <span className="spec-tag">{specTag}</span> : null}
      </div>
      {blocks.flatMap((block, index) => {
        if (block.kind === 'versions') {
          return block.items.map((version, versionIndex) => (
            <VersionRow key={version.label ?? versionIndex} {...version} />
          ));
        }
        return [<div key={index} className="rail-note">{block.text}</div>];
      })}
    </aside>
  );
}
