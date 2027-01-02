import { FocusRing } from '../FocusRing.jsx';
import { ICON_SETS } from './icons.jsx';
import { asset } from '../../assets.js';

// ChoiceTile - one swatch tile in an 08 ChoiceGroup: the preview box, the
// label under it and, on the selected tile, the accent dot.
//
// Props (the fixture's `items` entries of a group in 08-appearance.js)
//   preview   what the box previews, a discriminant:
//             'dark' | 'light'  the two themes (.themeswatch)
//             'image'           a built-in wallpaper, art in `image` (.swatch)
//             'glyphs'          one icon set, named in `glyphs` (.glyphs)
//             'own'             the add-your-own-image tile (.swatch.own)
//   image     asset tail for preview 'image', e.g. an assets/wallpapers/ entry
//   glyphs    icon set name for preview 'glyphs': 'set-a' | 'set-b'
//   label     the tile's name
//   selected  true: the accent dot before the label
//   detail    the small line under the label, e.g. 'Default'
//   focus     true: the small brackets, and the pill you pass in `flag`
//   flag      the light pill, e.g. 'Focus'
//
// The tile's box, padding, radius and type are mock.css `.choice`; the box,
// the pill and the brackets all sit inside the tile, which is what makes
// `.choice.focus` the stacking context that keeps the brackets whole.
export function ChoiceTile({ preview, image, glyphs, label, selected, detail, focus, flag }) {
  const className = ['choice', selected && 'selected', focus && 'focus'].filter(Boolean).join(' ');
  return (
    <div className={className}>
      {focus ? <FocusRing size="sm" /> : null}
      {flag ? <span className="flag">{flag}</span> : null}
      <Swatch preview={preview} image={image} glyphs={glyphs} />
      <div className="choice-label">
        {selected ? <span className="accent-dot" /> : null}
        {label}
      </div>
      {detail ? <small>{detail}</small> : null}
    </div>
  );
}

function Swatch({ preview, image, glyphs }) {
  if (preview === 'dark' || preview === 'light') {
    return <div className={`themeswatch ${preview}`}><i /><b /></div>;
  }
  if (preview === 'image') {
    return <div className="swatch" style={{ backgroundImage: `url(${asset(image)})` }} />;
  }
  if (preview === 'glyphs') {
    const Glyphs = ICON_SETS[glyphs];
    if (!Glyphs) throw new Error(`ChoiceTile: unknown icon set '${glyphs}'. Known: ${Object.keys(ICON_SETS).join(', ')}`);
    return <div className="glyphs"><Glyphs /></div>;
  }
  if (preview === 'own') {
    return <div className="swatch own">+</div>;
  }
  throw new Error(`ChoiceTile: unknown preview '${preview}'`);
}
