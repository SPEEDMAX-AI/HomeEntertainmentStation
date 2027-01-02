// Stylesheets a frame opts into.
//
// mock.css is the only sheet every frame loads, so it is imported once in
// main.jsx and goes through Vite's CSS pipeline (it @imports the design system
// and points at the wallpaper with url(), which has to be rewritten for the
// exported build).
//
// The v0.2 sheets carry no url() and each one is scoped to its own class names
// (.card.lv, .screen.lock-bg, .wall .card, ...), so they are linked per frame
// instead of being loaded globally: a fixture lists the sheets its hand-written
// frame links, and App injects exactly those, in order.
//
// The list mirrors the `rel="stylesheet"` tags of the HTML frames, e.g.
// 09-plugin-on links mock.css + v02.css. A new sheet is added here once.
import v02 from '../../v02.css?url';
import live from '../../live.css?url';
import lock from '../../lock.css?url';
import media from '../../media.css?url';
import mediaPlayback from '../../media-playback.css?url';
import smartHome from '../../smart-home.css?url';

export const SHEETS = {
  'v02': v02,
  'live': live,
  'lock': lock,
  'media': media,
  'media-playback': mediaPlayback,
  'smart-home': smartHome,
};
