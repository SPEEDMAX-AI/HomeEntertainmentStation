// The frames' base sheet: mock.css, which @imports the Speed Design System
// (apps/web-launcher-mock/design-system) and links that url() out to the
// wallpaper. Imported here rather than copied, so a visual rule change is still
// one edit in docs/product/mocks/mock.css.
//
// Its own module so that it is evaluated before families.css.js (see main.jsx):
// base rules first, family sheets after.
import '../../mock.css';
