// Frame fixture - data only. No markup, no classes, no sizes.
//
// 07-movie-folders (v0.1 · 12.0 · 7) - Content sources. A settings sub-page: no
// top bar, so `.screen.bare`. Focus opens on the first source row, OK on it
// removes it with no confirm, and `Add folder` is the last row.
//
// `view: 'settings'` per API.md §3 (`bare` screen, PageHead, group, row list,
// Hint). `breadcrumb` / `pageTitle` are PageHead's two lines; the row shapes are
// the three `ListItem` shapes of §4 - here two source rows (`.folder`) and one
// settings entry (`.set-row`). The box, padding, radius, bracket size and flag
// anchor are tokens and CSS per variant, so none of them lives here.
//
// The `items` list reads top to bottom: one group block (its heading, its rows,
// its hint) and then the entry row. `label` is the folder's last segment
// (displayName) - the path never goes on screen. `sub` is the hub's state line
// with the On/Off prefix dropped: the item count when the scan is fine, `Error`
// when it failed (`subError`).
export default {
  id: '07-movie-folders',
  documentTitle: '12.0 · 7 Content sources',
  view: 'settings',
  sheets: [],
  caption: {
    tag: 'SPEC',
    num: 'v0.1 · 12.0 · 7',
    name: 'Content sources',
    note: 'Removing stops scanning and never deletes files; OK on the focused row removes it, no confirm. Names only, no path. Subtitle is the hub\'s state.',
  },
  screen: {
    variant: 'bare',
    topBar: null,
    breadcrumb: 'Settings',
    pageTitle: 'Content sources',
    items: [
      {
        kind: 'group',
        title: 'Movie folders',
        items: [
          {
            variant: 'folder',
            label: 'movies',
            sub: '42 items',
            focus: { id: 'movies', flag: 'Focus · OK removes it' },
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
      // Entry row after the group, not inside it. `icon` is a glyph id (the
      // folder-plus glyph - see app/DEMAND-batch-c.md) and `go` is the trailing
      // chevron text the ListItem prop takes.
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
