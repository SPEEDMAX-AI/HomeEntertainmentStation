// Hydrates metadata for Steam library entries that Steam has cached locally.
// Installed games come from appmanifest files; uninstalled games come from
// Steam's local appcache/librarycache plus public Steam Store metadata.
// For an authoritative full owned-games list, set STEAM_API_KEY and STEAM_ID.
import { mkdir, readFile, readdir, writeFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const steamRoot = process.env.STEAM_ROOT || 'C:\\Program Files (x86)\\Steam';
const cachePath = path.join(root, '.cache', 'steam-library.json');
const libraryCache = path.join(steamRoot, 'appcache', 'librarycache');
const steamApps = path.join(steamRoot, 'steamapps');

async function readCache() {
  try { return JSON.parse(await readFile(cachePath, 'utf8')); } catch { return {}; }
}

async function localIds() {
  const ids = new Set();
  try {
    for (const entry of await readdir(libraryCache, { withFileTypes: true })) {
      if (entry.isDirectory() && /^\d+$/.test(entry.name)) ids.add(entry.name);
    }
  } catch {}
  try {
    for (const name of await readdir(steamApps)) {
      const match = name.match(/^appmanifest_(\d+)\.acf$/);
      if (match) ids.add(match[1]);
    }
  } catch {}
  return [...ids];
}

async function fetchMeta(appid) {
  try {
    const response = await fetch(`https://store.steampowered.com/api/appdetails?appids=${appid}&l=english&cc=us`, {
      signal: AbortSignal.timeout(10000),
    });
    if (!response.ok) return { retry: true };
    const payload = await response.json();
    const entry = payload?.[appid];
    if (!entry) return { retry: true };
    if (!entry.success || !entry.data) return { excluded: true, type: 'unavailable' };
    const data = entry.data;
    if (data.type !== 'game') return { excluded: true, type: data.type };
    return {
      appid,
      name: data.name,
      type: data.type,
      artworkFallback: data.header_image || data.capsule_image || data.screenshots?.[0]?.path_full || null,
      shortDescription: data.short_description || '',
    };
  } catch {
    return { retry: true };
  }
}

const cache = await readCache();
const ids = await localIds();
const queue = ids.filter((id) => !(id in cache));
console.log(`Local candidates: ${ids.length}; cached: ${ids.length - queue.length}; to fetch: ${queue.length}`);

let fetched = 0;
let cursor = 0;
async function worker() {
  while (cursor < queue.length) {
    const appid = queue[cursor++];
    const result = await fetchMeta(appid);
    if (!result.retry) cache[appid] = result;
    fetched++;
    if (fetched % 15 === 0) {
      await mkdir(path.dirname(cachePath), { recursive: true });
      await writeFile(cachePath, JSON.stringify(cache, null, 2));
      console.log(`Fetched ${fetched}/${queue.length}`);
    }
  }
}

await Promise.all(Array.from({ length: 6 }, () => worker()));
await mkdir(path.dirname(cachePath), { recursive: true });
await writeFile(cachePath, JSON.stringify(cache, null, 2));
const games = Object.values(cache).filter((entry) => !entry.excluded);
console.log(`Done. Games cached: ${games.length}`);
