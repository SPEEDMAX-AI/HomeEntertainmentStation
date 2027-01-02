import { Card } from '../Card.jsx';

// PreviewPanel - 08's right column: the panel that shows what the page is
// changing, with one card drawn at the preview's own size.
//
// Props (08-appearance.js `screen.preview`)
//   kicker  the .caps line, 'Preview'
//   card    Card props - the card, at the .mini size
//
// The panel's backdrop is the frame wallpaper in the panel's own box, not the
// wallpaper the page has selected: `.preview` carries it in mock.css. That is
// what the shipped PNG shows, so it stays.
//
// `.mini` reaches the card as `variant`, the extra-class prop Card already
// takes - the `.mini .art` / `.mini .title` rules are descendant rules of
// `.card.mini`, so the class has to sit on the card element itself.
export function PreviewPanel({ kicker, card }) {
  return (
    <section className="preview">
      <div className="preview-veil t-panel">
        <div className="caps">{kicker}</div>
        <Card variant="mini" {...card} />
      </div>
    </section>
  );
}
