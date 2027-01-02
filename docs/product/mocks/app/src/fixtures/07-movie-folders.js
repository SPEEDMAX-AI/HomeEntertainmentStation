// Frame fixture - data only. No markup, no classes, no sizes.
//
// 07-movie-folders (v0.1 · 12.0 · 7) - Content sources. A settings sub-page: no
// top bar, so `.screen.bare`. Focus opens on the first source row, OK on it
// removes it with no confirm, and `Add folder` is the last row.
//
// Shaped like 01-home.js, with settings-page keys the stage-0 shape has no home
// for yet (`caps`, `title`, `group`, `hint`, the ListItem rows) - see DEMAND-c.md
// G4. Every row is ListItem props; the box, padding, radius, bracket size and
// flag anchor are mock.css per variant, so no class and no size lives here.
//
// `label` is the folder's last segment (displayName) - the path never goes on
// screen. `sub` is the hub's state line with the On/Off prefix dropped: the item
// count when the scan is fine, `Error` when it failed (`subError`).
export default {
  id: '07-movie-folders',
  documentTitle: '12.0 · 7 Content sources',
  view: 'settings-page', // provisional name - see DEMAND-c.md
  caption: {
    tag: 'SPEC',
    num: 'v0.1 · 12.0 · 7',
    name: 'Content sources',
    note: 'Removing stops scanning and never deletes files; OK on the focused row removes it, no confirm. Names only, no path. Subtitle is the hub\'s state.',
  },
  screen: {
    variant: 'bare',
    topBar: null,
    caps: 'Settings',
    title: 'Content sources',
    group: {
      title: 'Movie folders',
      rows: [
        {
          variant: 'folder',
          label: 'movies',
          sub: '42 items',
          focus: true,
          flag: 'Focus · OK removes it',
          action: { label: 'Remove' },
        },
        {
          variant: 'folder',
          label: 'family',
          sub: 'Error',
          subError: true,
          action: { label: 'Remove' },
        },
      ],
      hint: 'Removing stops scanning. Files are not deleted, and adding the folder back restores its items and progress.',
    },
    // Entry rows after the group, not inside it: the way into the candidate page.
    // `icon` is a glyph id (see DEMAND-c.md G2) and `go` is the chevron text the
    // ListItem prop takes.
    rows: [
      {
        variant: 'set-row',
        standalone: true,
        icon: 'folder-plus',
        label: 'Add folder',
        sub: 'Choose from folders the hub can see',
        go: '›',
      },
    ],
  },
};
