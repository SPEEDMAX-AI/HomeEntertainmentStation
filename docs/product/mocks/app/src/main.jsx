import React from 'react';
import { createRoot } from 'react-dom/client';
import App from './App.jsx';
// mock.css is the frames' only shared sheet and the app's only stylesheet: it
// @imports the Speed Design System (apps/web-launcher-mock/design-system) and
// links that url() out to the wallpaper. Imported here rather than copied, so a
// visual rule change is still one edit in docs/product/mocks/mock.css.
import '../../mock.css';
// Per-family stylesheets: src/css/<family>.css is picked up by dropping the file
// in - no shared import list (API.md section 9, step 1).
import.meta.glob('./css/*.css', { eager: true });

// The frames' faces, at the weights the frames use. They are awaited before the
// first paint, so a still frame can never be shot in the fallback serif or sans
// (API.md §6): a screenshot that raced the font load would look almost right.
const FACES = [
  '450 20px "Instrument Sans"',
  '500 28px "Instrument Sans"',
  '800 34px Doto',
  '600 26px Doto',
  '700 26px Doto',
  '400 32px "LibreCaslonCond"',
  '500 32px "LibreCaslonCond"',
];

await Promise.all(FACES.map((face) => document.fonts.load(face).catch(() => {})));
await document.fonts.ready;

createRoot(document.getElementById('root')).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
