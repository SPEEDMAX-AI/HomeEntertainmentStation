import { asset } from '../assets.js';

// Poster - a portrait cover image. Landscape art belongs to Card; this is the
// tall one a dialog or a detail page stands next to its text.
//
// Props
//   src      asset path tail, e.g. 'artwork/interstellar.jpg' (see assets.js)
//   variant  'cover' (default) - the 172x248 cover beside a dialog's message
//            'detail'          - the item detail page's rail poster
//   alt      alt text (empty: the art is decoration, the message carries the meaning)
//
// Size, radius and crop are media.css / mock.css, not props.
export function Poster({ src, variant = 'cover', alt = '' }) {
  return <img className={variant === 'detail' ? 'detail-poster' : 'cover'} src={asset(src)} alt={alt} />;
}
