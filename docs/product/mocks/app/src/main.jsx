import React from 'react';
import { createRoot } from 'react-dom/client';
import App from './App.jsx';
// mock.css is the frames' only shared sheet and the app's only stylesheet: it
// @imports the Speed Design System (apps/web-launcher-mock/design-system) and
// links that url() out to the wallpaper. Imported here rather than copied, so a
// visual rule change is still one edit in docs/product/mocks/mock.css.
import '../../mock.css';

createRoot(document.getElementById('root')).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
