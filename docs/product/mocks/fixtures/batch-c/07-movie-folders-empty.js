// Frame 07 — Content sources, no source (docs/product/mocks/07-movie-folders-empty.html).
// Phase A: data only. No markup, no class names, no components.
// Field names follow the fixture idiom of apps/web-launcher-mock/src/data/launcher.js;
// the exact format is republished by the design line at the API freeze.

// The review annotation strip along the bottom edge: <b>SPEC</b> / .num / .screen-name / <em>.
export const caption = {
  spec: 'SPEC',
  num: 'v0.1 · 12.0 · 7',
  screenName: 'Content sources — no source',
  note: 'Where Add content on 12.0·3 lands: no source rows, focus already on Add folder. The empty-state wording stays on 12.0·3.',
};

// A settings sub-page: no top bar.
export const topBar = null;
export const caps = 'Settings';
export const pageTitle = 'Content sources';

// Zero sources: the group (its heading, the rows, the hint under them) is not drawn at all, and
// the page carries no empty-state sentence of its own — that wording belongs to 12.0·3.
export const group = null;

// The entrance row is the only row on the page, and it already has the focus. `icon` is a named
// glyph and `affordance: 'chevron'` is the › the component draws at the right end — the fixture
// says what the row does, not which glyph draws it.
export const entries = [
  {
    id: 'add-folder',
    icon: 'folder-plus',
    title: 'Add folder',
    subtitle: 'Choose from folders the hub can see',
    affordance: 'chevron',
  },
];

// One focus per screen; `id` names the focused element, `flag` is the annotation pill beside it.
export const focus = { id: 'add-folder', flag: 'Focus' };
