import { useEffect } from 'react';
import { FIXTURES } from './registry.js';
import { VIEWS } from './views/index.js';
import { SHEETS } from './sheets.js';

// The page renders one frame, named by `?frame=<fixture id>` - which is how the
// export script opens it, and what the frame PNGs are stills of. No frame named
// (a dev window) lists the fixtures instead.
export default function App() {
  const id = new URLSearchParams(window.location.search).get('frame');
  const frame = FIXTURES[id];
  useSheets((frame?.sheets ?? []).join(' '));

  useEffect(() => {
    document.title = frame ? frame.documentTitle : 'HomeEntertainmentStation - design frames';
  }, [frame]);

  if (!frame) return <FrameIndex />;

  const View = VIEWS[frame.view];
  if (!View) return <p>Frame {frame.id} names view &quot;{frame.view}&quot;, which src/views/index.js does not have.</p>;

  return <View frame={frame} />;
}

// A frame's extra stylesheets, linked in the fixture's order after mock.css.
// Each one is loaded only while that frame is on screen.
function useSheets(key) {
  useEffect(() => {
    const links = key
      .split(' ')
      .filter((name) => SHEETS[name])
      .map((name) => {
        const link = document.createElement('link');
        link.rel = 'stylesheet';
        link.href = SHEETS[name];
        document.head.append(link);
        return link;
      });
    return () => links.forEach((link) => link.remove());
  }, [key]);
}

function FrameIndex() {
  return (
    <ul>
      {Object.values(FIXTURES).map((frame) => (
        <li key={frame.id}>
          <a href={`?frame=${frame.id}`}>{frame.id} - {frame.caption.num} {frame.caption.name}</a>
        </li>
      ))}
    </ul>
  );
}
