// The frame shapes a fixture can name in `view`. A view file registers itself:
// `FooView.jsx` -> `foo` (the "View" suffix dropped, first letter lowercased).
// No shared list to edit - drop the file in, drop the fixture, run the export
// (API.md section 9, step 1).
const modules = import.meta.glob('./*.jsx', { eager: true });

export const VIEWS = Object.fromEntries(
  Object.entries(modules).map(([path, module]) => {
    const name = path.replace(/^\.\//, '').replace(/View\.jsx$/, '').replace(/\.jsx$/, '');
    return [name.charAt(0).toLowerCase() + name.slice(1), module.default ?? Object.values(module)[0]];
  }),
);