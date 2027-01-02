import { Caption } from './Caption.jsx';

// Frame - the fixed 1920x1080 document every mock is: the .frame box, the
// caption strip at its bottom edge, and the one Screen the frame draws.
//
// Props
//   caption   { tag, num, name, note } - see Caption.jsx
//   children  the Screen (or a Screen plus the overlay the frame puts on it)
//
// Size, overflow and position come from mock.css (`html, body` and `.frame`),
// which is what keeps a frame a 1920x1080 still.
export function Frame({ caption, children }) {
  return (
    <div className="frame">
      <Caption {...caption} />
      {children}
    </div>
  );
}
