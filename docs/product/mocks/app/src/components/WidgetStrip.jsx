import { RowHead } from './RowHead.jsx';

// WidgetStrip - a plugin widget: one strip, shorter than a content row, with its
// own row title (WIRE §8: one widget per row, one key per widget). It is not
// focusable and takes no focus ring.
//
// Props
//   title    the widget's own row title, e.g. 'Reminders'
//   meta     optional count in the heading flow
//   body     the line the plugin returns, e.g. 'Friday · Movie night at 8:00'
//   specTag  the light pill, e.g. 'Widget · shorter than a row'. It sits INSIDE
//            .widget-body, which is where mock.css `.widget .spec-tag` positions it
//
// The strip's height, its panel and its heading type are mock.css `.widget` /
// `.widget-body` / `.widget h2` - the same row-head family as a content row.
export function WidgetStrip({ title, meta, body, specTag }) {
  return (
    <section className="widget">
      <RowHead title={title} meta={meta} />
      <div className="widget-body t-panel">
        {body}
        {specTag ? <span className="spec-tag">{specTag}</span> : null}
      </div>
    </section>
  );
}
