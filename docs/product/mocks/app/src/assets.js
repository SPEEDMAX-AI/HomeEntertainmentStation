// Asset resolution.
//
// The frames draw artwork, wallpapers and the round logo that live in
// apps/web-launcher-mock (public/artwork, public/wallpapers and
// design-system/assets), which is outside this app. A fixture keeps the path
// tail the frame markup itself uses - 'artwork/dune-part-two.jpg',
// 'wallpapers/city.jpg', 'assets/logo_avatar.png' - and this module turns it
// into a URL the dev server and the exported build both resolve.
const sources = {
  ...import.meta.glob('../../../../../apps/web-launcher-mock/public/artwork/*', { eager: true, query: '?url', import: 'default' }),
  ...import.meta.glob('../../../../../apps/web-launcher-mock/public/wallpapers/*', { eager: true, query: '?url', import: 'default' }),
  ...import.meta.glob('../../../../../apps/web-launcher-mock/design-system/assets/**/*', { eager: true, query: '?url', import: 'default' }),
};

const urls = new Map();
for (const [path, url] of Object.entries(sources)) {
  const fromPublic = path.indexOf('/public/');
  const fromDesign = path.indexOf('/design-system/');
  if (fromPublic !== -1) urls.set(path.slice(fromPublic + '/public/'.length), url);
  else if (fromDesign !== -1) urls.set(path.slice(fromDesign + '/design-system/'.length), url);
}

export function asset(name) {
  const url = urls.get(name);
  if (!url) throw new Error(`Unknown asset '${name}'. Known: ${[...urls.keys()].sort().join(', ')}`);
  return url;
}
