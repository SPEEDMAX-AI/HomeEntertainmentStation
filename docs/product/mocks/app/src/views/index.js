// Views register by file name (API §9, parallel build): `src/views/<view>.jsx` is
// the view a fixture names with `view: '<view>'`, so adding a view is dropping a
// file in this directory - no shared file to edit. A view file default-exports
// one component that takes `{ frame }`.
//
// A file named `<Name>View.jsx` registers under `<name>` as well (`LiveGroupView`
// → `liveGroup`), so a family can keep the component naming the house style uses
// (`RowsView`, `LiveGroupView`) and still be named by the frame's view word
// (`rows`, `liveGroup`) in the fixture. Both spellings work.
//
// One owner per view file; the family owns that file and its
// `components/<family>/`. A view file default-exports its component; a file that
// only has a named export still registers (its first export is taken), and a
// file with no component at all is warned about and skipped rather than breaking
// the index.
const modules = import.meta.glob('./*.jsx', { eager: true });

export const VIEWS = {};
for (const [path, module] of Object.entries(modules)) {
  const file = path.replace(/^\.\//, '').replace(/\.jsx$/, '');
  const view = typeof module.default === 'function' ? module.default : Object.values(module).find((value) => typeof value === 'function');
  if (!view) {
    console.warn(`${path} exports no component - not registered as a view`);
    continue;
  }
  VIEWS[file] = view;
  if (file.endsWith('View') && file.length > 'View'.length) {
    const short = file.slice(0, -'View'.length);
    VIEWS[short.charAt(0).toLowerCase() + short.slice(1)] = view;
  }
}
