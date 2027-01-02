// Every file in fixtures/ is one frame. The registry globs the directory, so
// adding a frame is dropping a fixture file in there - no shared file to edit.
const modules = import.meta.glob('./fixtures/*.js', { eager: true });

export const FIXTURES = Object.fromEntries(
  Object.values(modules).map((module) => [module.default.id, module.default]),
);
