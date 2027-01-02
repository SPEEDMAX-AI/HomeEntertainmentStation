import { fileIcon } from './icons.jsx';

// Switched - the one static notice the box keeps after a successful input
// switch: the port glyph of that source, what it switched to, and how to come
// home. Nothing is focusable and nothing is read back - the TV is showing the
// real picture (82-input-switched).
//
// Props
//   icon     glyph name in components/files/icons.jsx ('hdmi-port')
//   title    'Switched to PlayStation 5'
//   message  'Press Back to come home'
//
// Placement, type and the glyph's own 1.4 stroke are the frames': `.sw-box`,
// `.sw-ico`, `.sw-title`, `.sw-back` and `.screen.in-switched` in v02.css.
export function Switched({ icon, title, message }) {
  const Glyph = fileIcon(icon);
  return (
    <div className="sw-box">
      <Glyph className="sw-ico" strokeWidth={1.4} />
      <h1 className="sw-title">{title}</h1>
      <p className="sw-back">{message}</p>
    </div>
  );
}
