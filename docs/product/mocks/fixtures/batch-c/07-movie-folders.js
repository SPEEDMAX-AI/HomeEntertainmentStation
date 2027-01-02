// Frame 07 — Content sources (docs/product/mocks/07-movie-folders.html).
// Phase A: data only. No markup, no class names, no components.
// Field names follow the fixture idiom of apps/web-launcher-mock/src/data/launcher.js;
// the exact format is republished by the design line at the API freeze.

// The review annotation strip along the bottom edge: <b>SPEC</b> / .num / .screen-name / <em>.
export const caption = {
  spec: 'SPEC',
  num: 'v0.1 · 12.0 · 7',
  screenName: 'Content sources',
  note: 'Removing stops scanning and never deletes files; OK on the focused row removes it, no confirm. Names only, no path. Subtitle is the hub\'s state.',
};

// A settings sub-page: no top bar. The kicker is the breadcrumb-shaped caps above the title.
export const topBar = null;
export const caps = 'Settings';
export const pageTitle = 'Content sources';

// The source list. `name` is the folder's last segment (displayName) — the path never goes on
// screen. `subtitle` is the hub's state line with the On/Off prefix dropped: the item count
// when the scan is fine, `Error` when it failed (`tone: 'error'` for the red ink).
// `action` is the trailing secondary button that OK on the focused row goes through with — the
// frame draws no confirm step.
export const group = {
  title: 'Movie folders',
  sources: [
    {
      id: 'movies',
      name: 'movies',
      subtitle: '42 items',
      tone: 'default',
      action: { id: 'remove-movies', kind: 'remove', label: 'Remove' },
    },
    {
      id: 'family',
      name: 'family',
      subtitle: 'Error',
      tone: 'error',
      action: { id: 'remove-family', kind: 'remove', label: 'Remove' },
    },
  ],
  hint: 'Removing stops scanning. Files are not deleted, and adding the folder back restores its items and progress.',
};

// Entry rows after the group (not inside it): the way into the candidate page. `icon` is a named
// glyph, not markup — the frame uses the same stroked folder glyph the design system draws at
// 24×24, stroke 1.8, round caps and joins, here with a plus inside. `affordance: 'chevron'` is
// the › at the right end.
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
// Focus starts on the first source row (the shell's Page::Sources { focus: 0 }).
export const focus = { id: 'movies', flag: 'Focus · OK removes it' };
