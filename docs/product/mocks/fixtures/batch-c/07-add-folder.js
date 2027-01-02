// Frame 07 — Content sources — Add folder (docs/product/mocks/07-add-folder.html).
// Phase A: data only. No markup, no class names, no components.
// Field names follow the fixture idiom of apps/web-launcher-mock/src/data/launcher.js;
// the exact format is republished by the design line at the API freeze.

// The review annotation strip along the bottom edge: <b>SPEC</b> / .num / .screen-name / <em>.
export const caption = {
  spec: 'SPEC',
  num: 'v0.1 · 12.0 · 7',
  screenName: 'Content sources — Add folder',
  note: 'From GET /v1/source-candidates. Names only, no path, no keyboard. OK adds it and returns to 12.0·7; Back cancels.',
};

// A settings sub-page: no top bar. The kicker is the breadcrumb-shaped caps above the title.
export const topBar = null;
export const caps = 'Settings › Content sources';
export const pageTitle = 'Add folder';

// Candidates from GET /v1/source-candidates: the folder name only. `path` exists on the wire but
// never goes on screen — it is only echoed back to POST /v1/sources, so the fixture does not
// carry it. No input box and no keyboard on this page; an empty list is handled by
// 07-add-folder-empty (one line, nothing to focus).
export const candidates = [
  { id: 'recordings', name: 'recordings', icon: 'folder' },
  { id: 'downloads', name: 'downloads', icon: 'folder' },
  { id: 'series', name: 'series', icon: 'folder' },
];

export const hint = 'Folders the hub can already see. Only the folder name is shown; the remote does not type a path. Choosing one adds it to Content sources.';

// One focus per screen; `id` names the focused element, `flag` is the annotation pill beside it.
// Focus lands on the first candidate.
export const focus = { id: 'recordings', flag: 'Focus' };
