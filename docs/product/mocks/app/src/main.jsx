import React from 'react';
import { createRoot } from 'react-dom/client';
import App from './App.jsx';
// Two modules, in this order, on purpose: the CSS order in the bundle follows
// module evaluation order, and Vite hoists a glob's imports above a module's own
// imports. base.css runs first (mock.css), then families.css (src/css/*.css) - so
// a family sheet can override a shared rule and still needs no shared edit.
import './base.css.js';
import './families.css.js';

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
