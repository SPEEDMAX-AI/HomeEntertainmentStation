// Every file in fixtures/ is one frame. The registry globs the directory, so
// adding a frame is dropping a fixture file in there - no shared file to edit.
const modules = import.meta.glob('./fixtures/*.js', { eager: true });
// A module with no default export (a shared data helper) is not a frame and must
// not break the index - guard on module.default?.id.

export const FIXTURES = Object.fromEntries(
  Object.values(modules)
    .filter((module) => module.default?.id)
    .map((module) => [module.default.id, module.default]),
);
