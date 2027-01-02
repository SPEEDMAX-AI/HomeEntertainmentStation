// Asset resolution.
//
// The frames draw artwork, wallpapers and the round logo that live in
// apps/web-launcher-mock (public/artwork, public/wallpapers and
// design-system/assets), which is outside this app. A fixture keeps the path
// tail the frame markup itself uses - 'artwork/dune-part-two.jpg',
// 'wallpapers/city.jpg', 'assets/logo_avatar.png' - and this module turns it
// into a URL the dev server and the exported build both resolve.
//
// This app's own pictures are the stand-in crops under assets/crops
// ('crops/2x3-lake.jpg', 'crops/1x1-original-2.jpg'): 2:3 and 1:1 cuts of those
// same landscape sources, made by assets/crops/make-crops.py for the slots
// whose aspect the sources do not have (59's game capsules, 54/55's show
// covers). That artwork tree is read-only, so the crops live here, not there.
const sources = {
  ...import.meta.glob('../../../../../apps/web-launcher-mock/public/artwork/*', { eager: true, query: '?url', import: 'default' }),
  ...import.meta.glob('../../../../../apps/web-launcher-mock/public/wallpapers/*', { eager: true, query: '?url', import: 'default' }),
  ...import.meta.glob('../../../../../apps/web-launcher-mock/design-system/assets/**/*', { eager: true, query: '?url', import: 'default' }),
  ...import.meta.glob('../assets/crops/*', { eager: true, query: '?url', import: 'default' }),
};

const urls = new Map();
for (const [path, url] of Object.entries(sources)) {
  const fromPublic = path.indexOf('/public/');
  const fromDesign = path.indexOf('/design-system/');
  const fromCrops = path.indexOf('/assets/crops/');
  if (fromPublic !== -1) urls.set(path.slice(fromPublic + '/public/'.length), url);
  else if (fromDesign !== -1) urls.set(path.slice(fromDesign + '/design-system/'.length), url);
  else if (fromCrops !== -1) urls.set(path.slice(fromCrops + '/assets/'.length), url);
}

export function asset(name) {
  const url = urls.get(name);
  if (!url) throw new Error(`Unknown asset '${name}'. Known: ${[...urls.keys()].sort().join(', ')}`);
  return url;
}
