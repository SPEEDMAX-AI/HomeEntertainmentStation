import { Card } from '../Card.jsx';
import { asset } from '../../assets.js';

// PreviewPanel - 08's right column: the panel that shows what the page is
// changing, with one card drawn at the preview's own size.
//
// Props (08-appearance.js `screen.preview`)
//   kicker    the .caps line, 'Preview'
//   backdrop  asset tail of the wallpaper the page has selected, e.g.
//             'assets/wallpapers/wallpaper-mosaic.png'; the panel paints it in
//             its own box. Without it mock.css `.preview` keeps the frame
//             wallpaper.
//   card      Card props - the card, at the .mini size
//
// The backdrop is the selected wallpaper, not the frame's own crop: the panel
// previews the change the page makes, so with Mosaic selected it shows Mosaic
// (it used to paint --frame-wallpaper, the v0.1 crop, which read as Red while
// the accent dot said Mosaic). The image is named in the fixture; the panel
// only resolves it through assets.js.
//
// `.mini` reaches the card as `variant`, the extra-class prop Card already
// takes - the `.mini .art` / `.mini .title` rules are descendant rules of
// `.card.mini`, so the class has to sit on the card element itself.
export function PreviewPanel({ kicker, card, backdrop }) {
  return (
    <section
      className="preview"
      style={backdrop ? { backgroundImage: `url(${asset(backdrop)})` } : undefined}
    >
      <div className="preview-veil t-panel">
        <div className="caps">{kicker}</div>
        <Card variant="mini" {...card} />
      </div>
    </section>
  );
}
