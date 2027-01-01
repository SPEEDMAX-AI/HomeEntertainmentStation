import http from 'node:http';
import { execFile, spawn } from 'node:child_process';
import { mkdir, readFile, readdir, writeFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';

const execFileAsync = promisify(execFile);
const root = path.dirname(fileURLToPath(import.meta.url));
const cacheRoot = process.env.RELAY_DATA_DIR || root;
const publicDir = path.join(root, 'public');
const port = Number(process.env.PORT || 4173);
const adb = process.env.ADB_PATH || path.join(process.env.LOCALAPPDATA || '', 'Android', 'Sdk', 'platform-tools', 'adb.exe');
const serial = process.env.ANDROID_SERIAL || 'emulator-5554';
const steamExe = process.env.STEAM_PATH || 'C:\\Program Files (x86)\\Steam\\steam.exe';
const defaultSteamApps = 'C:\\Program Files (x86)\\Steam\\steamapps';
const configuredWatchingApiUrl = (process.env.WATCHING_API_URL || '').replace(/\/$/, '');
let resolvedWatchingApiUrl = null;
let resolvedWatchingApiAt = 0;

// Prefer the Google TV emulator forward (8788) while it is healthy, then fall back
// to the physical TV Launcher forward (8787). WATCHING_API_URL overrides both.
async function resolveWatchingApiUrl() {
  if (configuredWatchingApiUrl) return configuredWatchingApiUrl;
  if (resolvedWatchingApiUrl && Date.now() - resolvedWatchingApiAt < 2000) return resolvedWatchingApiUrl;
  for (const candidate of ['http://127.0.0.1:8788', 'http://127.0.0.1:8787']) {
    try {
      const response = await fetch(`${candidate}/v1/health`, { signal: AbortSignal.timeout(700) });
      if (response.ok) {
        resolvedWatchingApiUrl = candidate;
        resolvedWatchingApiAt = Date.now();
        return candidate;
      }
    } catch {}
  }
  return 'http://127.0.0.1:8787';
}
const launchSerial = process.env.ANDROID_LAUNCH_SERIAL || serial;

const videos = [
  {
    id: 'big-buck-bunny',
    youtubeId: 'aqz-KE-bpKQ',
    title: 'Big Buck Bunny',
    subtitle: 'Blender Foundation · 4K 60fps',
    accent: '#ef5b43',
  },
  {
    id: 'sintel',
    youtubeId: 'eRsGyueVLvQ',
    title: 'Sintel',
    subtitle: 'Blender Foundation · Short film',
    accent: '#a88b70',
  },
  {
    id: 'blackberry',
    youtubeId: 'bJ5l6_yR68g',
    title: 'BlackBerry 10 in 2026',
    subtitle: 'YouTube Short · Retro computing',
    accent: '#b8394f',
  },
];

const state = {
  source: 'linux',
  selectedVideoId: null,
  selectedAppId: null,
  lastCommand: null,
};

const inputState = {
  seq: 0,
  connected: false,
  controller: null,
  buttons: {},
  updatedAt: null,
};
const inputStreams = new Set();
let inputHook = null;
let androidLaunchHook = null;
let previousInputButtons = {};
let comboHoldStartedAt = 0;
let comboHoldFired = false;

export function setInputHook(hook) {
  inputHook = typeof hook === 'function' ? hook : null;
}

export function setAndroidLaunchHook(hook) {
  androidLaunchHook = typeof hook === 'function' ? hook : null;
}

function notifyAndroidLaunch() {
  if (!androidLaunchHook) return;
  try { androidLaunchHook(); } catch {}
}

function broadcastInput() {
  const event = `event: input\ndata: ${JSON.stringify(inputState)}\n\n`;
  for (const response of inputStreams) {
    try { response.write(event); } catch { inputStreams.delete(response); }
  }
}

function runAdb(args, timeout = 10000) {
  return execFileAsync(adb, ['-s', serial, ...args], {
    timeout,
    windowsHide: true,
    maxBuffer: 4 * 1024 * 1024,
  });
}

function parseMediaSession(output) {
  const blocks = output.split(/\r?\n\r?\n/);
  const block = blocks.find((item) => item.includes('package=com.google.android.youtube.tv'));

  if (!block) {
    return { available: false, playback: 'unavailable', title: null, positionMs: null };
  }

  const stateMatch = block.match(/state=PlaybackState\s*\{state=([A-Z]+)\((\d+)\),\s*position=([^,]+)/);
  const descriptionMatch = block.match(/description=([^\r\n]+)/);
  const playbackCodes = { 0: 'none', 1: 'stopped', 2: 'paused', 3: 'playing', 4: 'fast-forwarding', 5: 'rewinding', 6: 'buffering', 7: 'error', 8: 'connecting', 9: 'skipped-next', 10: 'skipped-previous', 11: 'skipped-item' };
  const numericState = stateMatch?.[2];
  let title = descriptionMatch?.[1]?.trim() || null;
  if (title) {
    title = title.replace(/,\s*null\s*$/, '');
    const withoutUploader = title.match(/^(.*),\s*[^,]+$/);
    if (withoutUploader) title = withoutUploader[1];
  }

  return {
    available: true,
    playback: numericState ? playbackCodes[numericState] || numericState : 'unknown',
    title,
    positionMs: stateMatch ? Number(stateMatch[3]) : null,
  };
}

async function getAndroidStatus() {
  try {
    const [{ stdout: deviceState }, { stdout: sessions }] = await Promise.all([
      runAdb(['get-state']),
      runAdb(['shell', 'dumpsys', 'media_session']),
    ]);
    return {
      connected: deviceState.trim() === 'device',
      serial,
      ...parseMediaSession(sessions),
    };
  } catch (error) {
    return {
      connected: false,
      serial,
      available: false,
      playback: 'offline',
      title: null,
      positionMs: null,
      error: error.message,
    };
  }
}

async function playVideo(video) {
  const url = `https://www.youtube.com/watch?v=${video.youtubeId}`;
  // Android may simply resume an already-open YouTube activity for a repeated VIEW
  // intent. Force-stop the target app first so every Deep Link is a fresh launch.
  await runAdb(['shell', 'am', 'force-stop', 'com.google.android.youtube.tv'], 10000).catch(() => {});
  await runAdb([
    'shell', 'am', 'start',
    '-a', 'android.intent.action.VIEW',
    '-d', url,
    'com.google.android.youtube.tv',
  ], 15000);

  state.source = 'android';
  state.selectedVideoId = video.id;
  state.selectedAppId = null;
  state.lastCommand = { action: 'play', videoId: video.id, at: new Date().toISOString() };
  notifyAndroidLaunch();
  return getAndroidStatus();
}

function unescapeVdf(value) {
  return value.replace(/\\\\/g, '\\');
}

async function getSteamLibraries() {
  try {
    const vdf = await readFile(path.join(defaultSteamApps, 'libraryfolders.vdf'), 'utf8');
    const paths = [...vdf.matchAll(/"path"\s+"([^"]+)"/g)].map((match) => unescapeVdf(match[1]));
    return paths.length ? paths : [path.dirname(defaultSteamApps)];
  } catch {
    return [path.dirname(defaultSteamApps)];
  }
}

const artworkCachePath = path.join(cacheRoot, '.cache', 'steam-artwork.json');
let artworkCache = null;

async function loadArtworkCache() {
  if (artworkCache) return artworkCache;
  try {
    artworkCache = JSON.parse(await readFile(artworkCachePath, 'utf8'));
  } catch {
    artworkCache = {};
  }
  return artworkCache;
}

async function fetchStoreArtwork(appid) {
  try {
    const response = await fetch(`https://store.steampowered.com/api/appdetails?appids=${appid}&l=english`, {
      signal: AbortSignal.timeout(6000),
    });
    if (!response.ok) return null;
    const payload = await response.json();
    const data = payload?.[appid]?.data;
    return data?.header_image || data?.capsule_image || data?.screenshots?.[0]?.path_full || null;
  } catch {
    return null;
  }
}

async function getSteamGames() {
  const libraries = await getSteamLibraries();
  const games = [];

  for (const library of libraries) {
    const steamApps = path.join(library, 'steamapps');
    try {
      const manifests = (await readdir(steamApps)).filter((name) => /^appmanifest_\d+\.acf$/.test(name));
      for (const manifest of manifests) {
        const contents = await readFile(path.join(steamApps, manifest), 'utf8');
        const appid = contents.match(/"appid"\s+"(\d+)"/)?.[1];
        const name = contents.match(/"name"\s+"([^"]+)"/)?.[1];
        const installdir = contents.match(/"installdir"\s+"([^"]+)"/)?.[1];
        if (!appid || !name || appid === '228980') continue;
        games.push({
          appid,
          name,
          installdir,
          library,
          artwork: `https://cdn.cloudflare.steamstatic.com/steam/apps/${appid}/library_600x900_2x.jpg`,
        });
      }
    } catch {
      // Ignore libraries that are offline or no longer contain a steamapps folder.
    }
  }

  const cache = await loadArtworkCache();
  const uncached = games.filter((game) => !(game.appid in cache));
  if (uncached.length) {
    await Promise.all(uncached.map(async (game) => {
      cache[game.appid] = await fetchStoreArtwork(game.appid);
    }));
    await mkdir(path.dirname(artworkCachePath), { recursive: true });
    await writeFile(artworkCachePath, JSON.stringify(cache, null, 2));
  }

  return games
    .map((game) => ({ ...game, artworkFallback: cache[game.appid] || null }))
    .sort((a, b) => a.name.localeCompare(b.name));
}

let ownedGamesCache = { at: 0, key: null, games: null };

async function getOwnedGamesFromApi() {
  const key = process.env.STEAM_API_KEY;
  const steamId = process.env.STEAM_ID;
  if (!key || !steamId) return null;
  const cacheKey = `${steamId}:${key.slice(-6)}`;
  if (ownedGamesCache.games && ownedGamesCache.key === cacheKey && Date.now() - ownedGamesCache.at < 15 * 60 * 1000) {
    return ownedGamesCache.games;
  }
  try {
    const url = `https://api.steampowered.com/IPlayerService/GetOwnedGames/v1/?key=${encodeURIComponent(key)}&steamid=${encodeURIComponent(steamId)}&include_appinfo=1&include_played_free_games=1`;
    const response = await fetch(url, { signal: AbortSignal.timeout(10000) });
    if (!response.ok) return null;
    const payload = await response.json();
    const games = payload?.response?.games || null;
    if (games) ownedGamesCache = { at: Date.now(), key: cacheKey, games };
    return games;
  } catch {
    return null;
  }
}

async function getSteamLibrary() {
  const installed = await getSteamGames();
  const metadata = JSON.parse(await readFile(path.join(cacheRoot, '.cache', 'steam-library.json'), 'utf8').catch(() => '{}'));
  const installedIds = new Set(installed.map((game) => game.appid));
  const ignoredTool = /benchmark tool|dedicated server|source filmmaker|steamvr|soundtrack|season pass/i;

  for (const game of installed) {
    game.artworkFallback = game.artworkFallback || metadata[game.appid]?.artworkFallback || null;
  }

  const uninstalled = Object.values(metadata)
    .filter((entry) => entry && !entry.excluded && entry.type === 'game' && entry.appid && !installedIds.has(String(entry.appid)) && !ignoredTool.test(entry.name || ''))
    .map((entry) => ({
      appid: String(entry.appid),
      name: entry.name,
      type: 'game',
      installed: false,
      artwork: `https://cdn.cloudflare.steamstatic.com/steam/apps/${entry.appid}/library_600x900_2x.jpg`,
      artworkFallback: entry.artworkFallback || null,
      shortDescription: entry.shortDescription || '',
    }));

  // Optional authoritative path: Steam Web API returns every owned game, including
  // titles that were never downloaded and therefore have no local cache entry.
  const owned = await getOwnedGamesFromApi();
  if (owned) {
    const artwork = await loadArtworkCache();
    const known = new Set(uninstalled.map((game) => game.appid));
    for (const game of owned) {
      const appid = String(game.appid);
      if (installedIds.has(appid) || known.has(appid) || ignoredTool.test(game.name || '')) continue;
      known.add(appid);
      uninstalled.push({
        appid,
        name: game.name,
        type: 'game',
        installed: false,
        playtimeMinutes: game.playtime_forever || 0,
        artwork: `https://cdn.cloudflare.steamstatic.com/steam/apps/${appid}/library_600x900_2x.jpg`,
        artworkFallback: metadata[appid]?.artworkFallback || artwork[appid] || null,
      });
    }
    uninstalled.sort((a, b) => a.name.localeCompare(b.name));
  }

  const all = [...installed.map((game) => ({ ...game, installed: true })), ...uninstalled]
    .sort((a, b) => a.name.localeCompare(b.name));

  return { installed: installed.map((game) => ({ ...game, installed: true })), uninstalled, all };
}

let watchingCache = { at: 0, data: null };

async function fetchWatchingFromLauncher(force = false) {
  if (!force && watchingCache.data && Date.now() - watchingCache.at < 3000) return watchingCache.data;
  try {
    let cursor = null;
    let pages = 0;
    let continueWatching = null;
    let continueTotal = 0;
    const recommended = [];
    let recommendedTotal = 0;
    let nextCursor = null;
    let revision = null;

    do {
      const query = `limit=50${cursor ? `&cursor=${encodeURIComponent(cursor)}` : ''}`;
      const apiBase = await resolveWatchingApiUrl();
      const response = await fetch(`${apiBase}/v1/watching?${query}`, { signal: AbortSignal.timeout(5000) });
      if (!response.ok) throw new Error(`Launcher API returned ${response.status}`);
      const payload = await response.json();
      pages += 1;
      const cw = payload.sections?.find((section) => section.id === 'continue-watching');
      const rec = payload.sections?.find((section) => section.id === 'recommended');
      if (pages === 1) {
        continueWatching = cw?.items || [];
        continueTotal = cw?.total ?? continueWatching.length;
        revision = payload.revision || null;
      }
      recommended.push(...(rec?.items || []));
      recommendedTotal = rec?.total ?? recommended.length;
      nextCursor = rec?.nextCursor || null;
      cursor = nextCursor;
    } while (cursor && pages < 12);

    const data = {
      available: true,
      revision: revision || `${pages}:${recommended.length}:${continueWatching?.length || 0}`,
      generatedAt: new Date().toISOString(),
      continueWatching,
      continueTotal,
      recommended,
      recommendedTotal,
      pages,
    };
    watchingCache = { at: Date.now(), data };
    return data;
  } catch (error) {
    return {
      available: false,
      error: error.message,
      continueWatching: [],
      continueTotal: 0,
      recommended: [],
      recommendedTotal: 0,
      pages: 0,
    };
  }
}

function shellQuote(value) {
  return `'${String(value).replace(/'/g, `'\\''`)}'`;
}

// `am start` cannot resolve an Android `intent://...;end` URI directly on all TV
// builds. Convert it to the underlying https/deeplink URL + package/component parts.
function normalizeAndroidIntent(rawUri, packageHint) {
  const result = { uri: rawUri, pkg: packageHint || '', component: '' };
  if (!/^intent:/i.test(rawUri)) return result;
  const hashIndex = rawUri.indexOf('#Intent;');
  let body = '';
  let fragment = '';
  if (hashIndex >= 0) {
    body = rawUri.slice('intent:'.length, hashIndex);
    fragment = rawUri.slice(hashIndex + '#Intent;'.length).replace(/;end$/i, '');
  } else if (/^intent:#Intent;/i.test(rawUri)) {
    fragment = rawUri.slice('intent:#Intent;'.length).replace(/;end$/i, '');
  }
  const params = {};
  for (const part of fragment.split(';')) {
    const eq = part.indexOf('=');
    if (eq > 0) params[part.slice(0, eq)] = part.slice(eq + 1);
  }
  if (params.package) result.pkg = params.package;
  if (params.component) result.component = params.component;
  if (params.scheme && body && body !== '//') {
    result.uri = body.startsWith('/') ? `${params.scheme}:${body}` : `${params.scheme}://${body}`;
  } else if (params['S.browser_fallback_url']) {
    try { result.uri = decodeURIComponent(params['S.browser_fallback_url']); } catch {}
  } else {
    throw new Error('Unsupported Android Intent link');
  }
  return result;
}

function friendlyAndroidLaunchError(error) {
  const text = String(error?.stderr || error?.message || error || '');
  if (/unable to resolve Intent|Activity not started/i.test(text)) return 'This item is not available in the target TV app';
  if (/does not exist|not installed|Unknown package/i.test(text)) return 'Target TV app is not installed on Android TV';
  const lines = text.split(/\r?\n/).map((line) => line.trim()).filter(Boolean);
  const last = lines[lines.length - 1] || 'Android launch failed';
  return last.replace(/^Error:\s*/i, '').replace(/^Command failed:.*$/i, 'ADB launch failed').slice(0, 180);
}

async function launchAndroidItem(launch) {
  if (!launch || typeof launch !== 'object') throw new Error('Missing launch descriptor');
  let uri = typeof launch.uri === 'string' ? launch.uri.trim() : '';
  let pkg = typeof launch.package === 'string' ? launch.package.trim() : '';
  let component = '';
  if (uri.length > 8000) throw new Error('Launch URI too long');
  if (uri) {
    const normalized = normalizeAndroidIntent(uri, pkg);
    uri = normalized.uri;
    pkg = normalized.pkg;
    component = normalized.component;
  }
  if (pkg && !/^[A-Za-z0-9_.]+$/.test(pkg)) throw new Error('Invalid Android package');
  if (component && !/^[A-Za-z0-9_.$/]+$/.test(component)) throw new Error('Invalid Android component');

  if (uri) {
    // Repeated external Deep Links otherwise just bring the existing Activity to front.
    // Stop the explicit target app first so the Intent performs a fresh launch/playback.
    if (pkg && !pkg.startsWith('com.android.')) {
      const stopCommand = ['am', 'force-stop', pkg].map(shellQuote).join(' ');
      await execFileAsync(adb, ['-s', launchSerial, 'shell', stopCommand], { timeout: 10000, windowsHide: true }).catch(() => {});
    }
    const args = ['am', 'start'];
    if (component) {
      args.push('-n', component);
    } else {
      args.push('-a', 'android.intent.action.VIEW', '-d', uri);
      if (pkg) args.push('-p', pkg);
    }
    const command = args.map(shellQuote).join(' ');
    await execFileAsync(adb, ['-s', launchSerial, 'shell', command], { timeout: 15000, windowsHide: true });
  } else if (pkg) {
    const command = ['monkey', '-p', pkg, '-c', 'android.intent.category.LAUNCHER', '1'].map(shellQuote).join(' ');
    await execFileAsync(adb, ['-s', launchSerial, 'shell', command], { timeout: 15000, windowsHide: true });
  } else {
    throw new Error('Launch descriptor has no URI or package');
  }

  state.source = 'android';
  state.selectedVideoId = null;
  state.selectedAppId = null;
  state.lastCommand = { action: 'launch-android', uri, package: pkg || null, at: new Date().toISOString() };
  notifyAndroidLaunch();
}

function launchSteam(uri, appid = null, action = 'launch') {
  const child = spawn(steamExe, [uri], { detached: true, stdio: 'ignore', windowsHide: false });
  child.unref();
  state.source = 'steam';
  state.selectedVideoId = null;
  state.selectedAppId = appid;
  state.lastCommand = { action, appid, uri, at: new Date().toISOString() };
}

function sendJson(res, statusCode, value) {
  const body = JSON.stringify(value);
  res.writeHead(statusCode, {
    'Content-Type': 'application/json; charset=utf-8',
    'Content-Length': Buffer.byteLength(body),
    'Cache-Control': 'no-store',
  });
  res.end(body);
}

async function readJson(req) {
  let body = '';
  for await (const chunk of req) {
    body += chunk;
    if (body.length > 16_000) throw new Error('Request body too large');
  }
  return body ? JSON.parse(body) : {};
}

const mimeTypes = {
  '.html': 'text/html; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.json': 'application/json; charset=utf-8',
  '.png': 'image/png',
  '.svg': 'image/svg+xml',
};

async function serveStatic(req, res) {
  const requestPath = new URL(req.url, 'http://localhost').pathname;
  const relativePath = requestPath === '/' ? 'index.html' : decodeURIComponent(requestPath.slice(1));
  const filePath = path.resolve(publicDir, relativePath);
  if (!filePath.startsWith(`${publicDir}${path.sep}`)) {
    sendJson(res, 403, { error: 'Forbidden' });
    return;
  }

  try {
    const contents = await readFile(filePath);
    res.writeHead(200, { 'Content-Type': mimeTypes[path.extname(filePath)] || 'application/octet-stream' });
    res.end(contents);
  } catch {
    sendJson(res, 404, { error: 'Not found' });
  }
}

const server = http.createServer(async (req, res) => {
  try {
    const url = new URL(req.url, 'http://localhost');

    if (req.method === 'GET' && url.pathname === '/api/videos') {
      sendJson(res, 200, { videos: videos.map((video) => ({ ...video, thumbnail: `https://i.ytimg.com/vi/${video.youtubeId}/maxresdefault.jpg`, thumbnailFallback: `https://i.ytimg.com/vi/${video.youtubeId}/hqdefault.jpg` })) });
      return;
    }

    if (req.method === 'GET' && url.pathname === '/api/status') {
      const android = await getAndroidStatus();
      const selectedVideo = videos.find((video) => video.id === state.selectedVideoId) || null;
      const library = await getSteamLibrary();
      const selectedGame = library.all.find((game) => game.appid === state.selectedAppId) || null;
      sendJson(res, 200, { source: state.source, selectedVideo, selectedGame, lastCommand: state.lastCommand, android });
      return;
    }

    if (req.method === 'GET' && url.pathname === '/api/watching') {
      const force = url.searchParams.get('fresh') === '1';
      const data = await fetchWatchingFromLauncher(force);
      sendJson(res, 200, { apiUrl: resolvedWatchingApiUrl || configuredWatchingApiUrl || 'http://127.0.0.1:8787', ...data });
      return;
    }

    if (req.method === 'POST' && url.pathname === '/api/android/launch') {
      const body = await readJson(req);
      try {
        await launchAndroidItem(body.launch);
        sendJson(res, 200, { ok: true, source: state.source });
      } catch (error) {
        sendJson(res, 502, { error: friendlyAndroidLaunchError(error) });
      }
      return;
    }

    if (req.method === 'GET' && url.pathname === '/api/games') {
      const library = await getSteamLibrary();
      sendJson(res, 200, { games: library.all, installed: library.installed, uninstalled: library.uninstalled });
      return;
    }

    if (req.method === 'POST' && url.pathname === '/api/games/launch') {
      const body = await readJson(req);
      const library = await getSteamLibrary();
      const game = library.all.find((item) => item.appid === String(body.appid || ''));
      if (!game) {
        sendJson(res, 400, { error: 'Unknown appid' });
        return;
      }
      const uri = `steam://rungameid/${game.appid}`;
      launchSteam(uri, game.appid, 'launch-game');
      sendJson(res, 200, { ok: true, source: state.source, selectedGame: game, uri });
      return;
    }

    if (req.method === 'POST' && url.pathname === '/api/steam/bigpicture') {
      launchSteam('steam://open/bigpicture', null, 'open-bigpicture');
      sendJson(res, 200, { ok: true, source: state.source, uri: 'steam://open/bigpicture' });
      return;
    }

    if (req.method === 'POST' && url.pathname === '/api/play') {
      const body = await readJson(req);
      const video = videos.find((item) => item.id === body.videoId);
      if (!video) {
        sendJson(res, 400, { error: 'Unknown videoId' });
        return;
      }
      const android = await playVideo(video);
      sendJson(res, 200, { ok: true, source: state.source, selectedVideo: video, android });
      return;
    }

    if (req.method === 'POST' && url.pathname === '/api/return') {
      state.source = 'linux';
      state.lastCommand = { action: 'return', at: new Date().toISOString() };
      sendJson(res, 200, { ok: true, source: state.source });
      return;
    }

    if (req.method === 'GET' && url.pathname === '/api/health') {
      sendJson(res, 200, { ok: true, adb, serial, pid: process.pid });
      return;
    }

    if (req.method === 'GET' && url.pathname === '/api/input') {
      sendJson(res, 200, inputState);
      return;
    }

    if (req.method === 'GET' && url.pathname === '/api/input/stream') {
      res.writeHead(200, {
        'Content-Type': 'text/event-stream; charset=utf-8',
        'Cache-Control': 'no-cache, no-transform',
        Connection: 'keep-alive',
        'X-Accel-Buffering': 'no',
      });
      res.write(`event: input\ndata: ${JSON.stringify(inputState)}\n\n`);
      inputStreams.add(res);
      req.on('close', () => inputStreams.delete(res));
      return;
    }

    if (req.method === 'POST' && url.pathname === '/api/input') {
      const body = await readJson(req);
      inputState.seq += 1;
      inputState.connected = Boolean(body.connected);
      inputState.controller = typeof body.controller === 'string' ? body.controller.slice(0, 80) : null;
      inputState.buttons = body.buttons && typeof body.buttons === 'object' ? body.buttons : {};
      inputState.updatedAt = new Date().toISOString();

      // Handle the TV↔App switch in the Electron main process on real button edges.
      // This still works when the TV BrowserWindow is hidden and its renderer is frozen.
      // Deliberate long-press combo: hold Menu/Options (or Guide) + View/Select
      // together for 800 ms. A short accidental combo or single button press in a
      // game never switches the TV shell.
      const comboDown = Boolean((inputState.buttons.menu || inputState.buttons.guide) && inputState.buttons.view);
      const now = Date.now();
      if (comboDown) {
        if (!comboHoldStartedAt) comboHoldStartedAt = now;
        if (!comboHoldFired && now - comboHoldStartedAt >= 800) {
          comboHoldFired = true;
          if (inputHook) {
            try { inputHook({ type: 'button-combo-hold' }); } catch {}
          }
        }
      } else {
        comboHoldStartedAt = 0;
        comboHoldFired = false;
      }
      previousInputButtons = { ...inputState.buttons };
      if (inputHook) {
        try { inputHook({ type: 'input-state', connected: inputState.connected, buttons: inputState.buttons }); } catch {}
      }
      broadcastInput();
      sendJson(res, 200, { ok: true, seq: inputState.seq });
      return;
    }

    if (url.pathname.startsWith('/api/')) {
      sendJson(res, 404, { error: 'Unknown API endpoint' });
      return;
    }

    await serveStatic(req, res);
  } catch (error) {
    sendJson(res, 500, { error: error.message });
  }
});

server.listen(port, '127.0.0.1', () => {
  console.log(`Home Entertainment Lab: http://127.0.0.1:${port}`);
  console.log(`Android target: ${serial}`);
  console.log(`ADB: ${adb}`);
});
