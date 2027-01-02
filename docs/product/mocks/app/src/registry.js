// Every file in fixtures/ is one frame. The registry globs the directory, so
// adding a frame is dropping a fixture file in there - no shared file to edit.
// A shared data module goes in fixtures/shared/ (the glob does not cross a `/`),
// and a file without a default export carrying an `id` is skipped rather than
// breaking the index (API §8 A4).
const modules = import.meta.glob('./fixtures/*.js', { eager: true });

export const FIXTURES = {};
for (const [path, module] of Object.entries(modules)) {
  const frame = module.default;
  if (frame?.id) FIXTURES[frame.id] = frame;
  else console.warn(`${path} has no default export with an id - skipped`);
}
