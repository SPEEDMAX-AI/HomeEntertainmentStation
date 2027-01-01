'use strict';

/*
 * Relay TV · IPTV main-process service.
 *
 * Responsibilities (all network + storage stays in the main process):
 *   - fetch M3U subscriptions / XMLTV guides with timeouts, size limits and
 *     503 + Retry-After handling (first-start initialisation of self-hosted
 *     iPTV backends can take minutes),
 *   - parse playlists with `iptv-playlist-parser` and guides with `saxes`,
 *   - persist playlists / channels / favourites / EPG in SQLite (node:sqlite)
 *     under app.getPath('userData')/iptv.db,
 *   - cache the raw M3U in userData/iptv/<id>.m3u for offline recovery,
 *   - expose a narrow IPC surface consumed by preload.cjs (window.iptv).
 *
 * The renderer never receives a generic network/fs bridge. Channel URLs are
 * never pre-probed here: only the channel the user explicitly selects is handed
 * to the renderer's player, so the backend's anti-bulk-probe guard is honoured.
 */

const fs = require('node:fs');
const path = require('node:path');
const crypto = require('node:crypto');
const playlistParser = require('iptv-playlist-parser');
const { IptvStore, DEFAULT_GROUP } = require('./iptv-db.cjs');
const { parseXmltv } = require('./iptv-epg.cjs');

const MINUTE = 60 * 1000;
const HOUR = 60 * MINUTE;
const M3U_TIMEOUT_MS = 30 * 1000;
const EPG_TIMEOUT_MS = 60 * 1000;
const M3U_MAX_BYTES = 32 * 1024 * 1024;
const EPG_MAX_BYTES = 96 * 1024 * 1024;
const AUTO_TICK_MS = 5 * MINUTE;
const AUTO_FIRST_DELAY_MS = 20 * 1000;
const FAILURE_BACKOFF_MS = 15 * MINUTE;

const DEFAULT_SETTINGS = Object.freeze({
  refreshHours: 8,
  epgRefreshHours: 6,
  lastPlaylistId: null,
  lastGroup: null,
  lastChannelId: null,
  muted: false,
});

function iptvError(code, message, extra = {}) {
  const error = new Error(message);
  error.code = code;
  error.extra = extra;
  return error;
}

function publicError(error, extra = {}) {
  const code = error?.code && typeof error.code === 'string' && /^[A-Z0-9_]+$/.test(error.code) ? error.code : 'INTERNAL';
  const payload = {
    ok: false,
    code,
    message: error?.message || 'Unexpected IPTV error',
    ...(error?.extra && typeof error.extra === 'object' ? error.extra : {}),
    ...extra,
  };
  return payload;
}

/**
 * Validate a user supplied URL. Only http(s) is accepted; the original string
 * is returned untouched so query parameters (?relay=2, ?catchup=shift, ...) are
 * stored exactly as pasted. Private/LAN hosts are intentionally allowed because
 * self-hosted iPTV servers commonly live on localhost / a LAN address and the
 * user is explicitly configuring their own source.
 */
function validateHttpUrl(raw, label = 'URL') {
  if (typeof raw !== 'string') throw iptvError('INVALID_URL', `${label} is required.`);
  const value = raw.trim();
  if (!value) throw iptvError('INVALID_URL', `${label} is required.`);
  if (value.length > 4096) throw iptvError('INVALID_URL', `${label} is too long.`);
  let parsed;
  try {
    parsed = new URL(value);
  } catch {
    throw iptvError('INVALID_URL', `${label} is not a valid URL.`);
  }
  if (parsed.protocol !== 'http:' && parsed.protocol !== 'https:') {
    throw iptvError('INVALID_URL', `${label} must start with http:// or https:// (got ${parsed.protocol}).`);
  }
  if (!parsed.hostname) throw iptvError('INVALID_URL', `${label} has no host.`);
  return value;
}

function tryValidateHttpUrl(raw) {
  try { return validateHttpUrl(raw); } catch { return null; }
}

function parseRetryAfter(value, fallbackSeconds = 30) {
  if (!value) return fallbackSeconds;
  const trimmed = String(value).trim();
  if (/^\d+$/.test(trimmed)) {
    const seconds = Number(trimmed);
    return Math.max(1, Math.min(600, Number.isFinite(seconds) ? seconds : fallbackSeconds));
  }
  const date = Date.parse(trimmed);
  if (Number.isFinite(date)) {
    const seconds = Math.ceil((date - Date.now()) / 1000);
    return Math.max(1, Math.min(600, seconds));
  }
  return fallbackSeconds;
}

async function readBodyLimited(response, maxBytes) {
  const declared = Number(response.headers.get('content-length'));
  if (Number.isFinite(declared) && declared > maxBytes) {
    try { await response.body?.cancel(); } catch {}
    throw iptvError('TOO_LARGE', `Response is too large (${Math.round(declared / 1024 / 1024)} MB).`);
  }
  if (!response.body) return '';
  const reader = response.body.getReader();
  const chunks = [];
  let total = 0;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    if (!value) continue;
    total += value.byteLength;
    if (total > maxBytes) {
      try { await reader.cancel(); } catch {}
      throw iptvError('TOO_LARGE', `Response exceeded the ${Math.round(maxBytes / 1024 / 1024)} MB limit.`);
    }
    chunks.push(Buffer.from(value.buffer, value.byteOffset, value.byteLength));
  }
  return Buffer.concat(chunks, total).toString('utf8');
}

/**
 * Fetch a subscription or guide. Never retries by itself.
 * @returns {Promise<{ text: string, finalUrl: string, contentType: string }>}
 */
async function fetchResource(url, options = {}) {
  const timeoutMs = options.timeoutMs || M3U_TIMEOUT_MS;
  const maxBytes = options.maxBytes || M3U_MAX_BYTES;
  const fetchImpl = options.fetchImpl || fetch;
  const label = options.label || 'Resource';
  const safeUrl = validateHttpUrl(url, label);

  let response;
  try {
    response = await fetchImpl(safeUrl, {
      method: 'GET',
      redirect: 'follow',
      signal: AbortSignal.timeout(timeoutMs),
      headers: {
        'User-Agent': options.userAgent || 'RelayTV/0.1 (Electron; IPTV)',
        Accept: options.accept || '*/*',
        'Cache-Control': 'no-cache',
      },
    });
  } catch (error) {
    if (error?.name === 'TimeoutError' || error?.name === 'AbortError') {
      throw iptvError('TIMEOUT', `${label} request timed out after ${Math.round(timeoutMs / 1000)}s.`);
    }
    const cause = error?.cause?.code || error?.code || '';
    throw iptvError('NETWORK_ERROR', `Could not reach ${label.toLowerCase()} server${cause ? ` (${cause})` : ''}. ${error?.message || ''}`.trim());
  }

  if (response.status === 503) {
    const retryAfter = parseRetryAfter(response.headers.get('retry-after'), 30);
    try { await response.body?.cancel(); } catch {}
    throw iptvError('INITIALIZING', `IPTV service is still starting up (HTTP 503). It may take a few minutes on first start — retry in ${retryAfter}s.`, { retryAfter, status: 503 });
  }
  if (response.status === 429) {
    const retryAfter = parseRetryAfter(response.headers.get('retry-after'), 30);
    try { await response.body?.cancel(); } catch {}
    throw iptvError('RATE_LIMITED', `Server asked to slow down (HTTP 429). Retry in ${retryAfter}s.`, { retryAfter, status: 429 });
  }
  if (!response.ok) {
    let detail = '';
    try { detail = (await response.text()).replace(/\s+/g, ' ').trim().slice(0, 200); } catch {}
    throw iptvError('HTTP_ERROR', `${label} server returned HTTP ${response.status}${detail ? ` — ${detail}` : ''}.`, { status: response.status });
  }

  let text;
  try {
    text = await readBodyLimited(response, maxBytes);
  } catch (error) {
    if (error?.name === 'TimeoutError' || error?.name === 'AbortError') {
      throw iptvError('TIMEOUT', `${label} download took longer than ${Math.round(timeoutMs / 1000)}s.`);
    }
    if (error?.code) throw error;
    throw iptvError('NETWORK_ERROR', `${label} download failed: ${error?.message || error}`);
  }
  return { text, finalUrl: response.url || safeUrl, contentType: response.headers.get('content-type') || '' };
}

function messageFromBody(text, fallback) {
  const trimmed = String(text || '').trim();
  if (!trimmed) return fallback;
  try {
    const parsed = JSON.parse(trimmed);
    if (typeof parsed === 'string') return parsed.slice(0, 300) || fallback;
    const message = parsed.message || parsed.error || parsed.msg || parsed.desc || parsed.detail;
    if (typeof message === 'string' && message.trim()) return message.trim().slice(0, 300);
  } catch {}
  if (trimmed.startsWith('<')) return fallback;
  return trimmed.replace(/\s+/g, ' ').slice(0, 300);
}

/**
 * Parse M3U text with iptv-playlist-parser. Returns channels (in playlist
 * order, duplicates by URL removed) plus the header's x-tvg-url if present.
 */
function parseM3uText(text) {
  const cleaned = String(text == null ? '' : text).replace(/^\uFEFF/, '');
  if (!/^#EXTM3U/.test(cleaned.trimStart())) {
    const hint = messageFromBody(cleaned, '');
    throw iptvError('INVALID_PLAYLIST', hint
      ? `The server did not return an M3U playlist: ${hint}`
      : 'Response is not an M3U playlist (missing #EXTM3U header).');
  }
  let parsed;
  try {
    parsed = playlistParser.parse(cleaned);
  } catch (error) {
    throw iptvError('INVALID_PLAYLIST', `M3U playlist could not be parsed: ${error?.message || error}`);
  }
  const header = parsed.header?.attrs || {};
  const channels = [];
  const seen = new Set();
  for (const item of parsed.items || []) {
    const rawUrl = String(item.url || '').trim();
    if (!rawUrl) continue;
    // Strip VLC-style pipe options (url|User-Agent=...); the player cannot send them.
    const url = rawUrl.split('|')[0].trim();
    if (!url || seen.has(url)) continue;
    seen.add(url);
    const tvgName = String(item.tvg?.name || '').trim();
    const name = String(item.name || '').trim() || tvgName || url;
    channels.push({
      name,
      group: String(item.group?.title || '').trim() || DEFAULT_GROUP,
      tvgId: String(item.tvg?.id || '').trim(),
      tvgName,
      tvgLogo: String(item.tvg?.logo || '').trim(),
      url,
    });
  }
  if (!channels.length) throw iptvError('EMPTY_PLAYLIST', 'The playlist contains no channels.');
  return {
    channels,
    epgUrl: tryValidateHttpUrl(header['x-tvg-url'] || header['url-tvg'] || '') || null,
    header: header.raw || '',
  };
}

function classifyChannelUrl(rawUrl) {
  const raw = String(rawUrl || '').trim();
  let parsed;
  try {
    parsed = new URL(raw);
  } catch {
    return { protocol: '', kind: 'unsupported', playable: false, reason: 'Invalid channel URL.' };
  }
  const protocol = parsed.protocol.replace(/:$/, '').toLowerCase();
  if (protocol !== 'http' && protocol !== 'https') {
    return {
      protocol,
      kind: 'unsupported',
      playable: false,
      reason: `${protocol.toUpperCase()} streams cannot be played by the built-in HLS player. Use an HLS (.m3u8) source or an external player.`,
    };
  }
  const pathname = parsed.pathname.toLowerCase();
  if (/\.(mp4|m4v|webm|mov|ogv|ogg)$/.test(pathname)) {
    return { protocol, kind: 'native', playable: true, reason: null };
  }
  if (/\.flv$/.test(pathname)) {
    return { protocol, kind: 'unsupported', playable: false, reason: 'FLV streams are not supported by the built-in player. Use an HLS (.m3u8) source or an external player.' };
  }
  if (/\.(mp3|aac|m4a|wav|flac)$/.test(pathname)) {
    return { protocol, kind: 'native', playable: true, reason: null };
  }
  // .m3u8, extensionless server redirects (/proxy/123, /relay/...) are left to hls.js.
  return { protocol, kind: 'hls', playable: true, reason: null };
}

function formatChannel(row) {
  const classification = classifyChannelUrl(row.url);
  return {
    id: row.id,
    playlistId: row.playlist_id,
    name: row.name,
    group: row.group_name,
    tvgId: row.tvg_id || '',
    tvgName: row.tvg_name || '',
    tvgLogo: row.tvg_logo || '',
    url: row.url,
    sortOrder: row.sort_order,
    favorite: Boolean(row.favorite),
    hidden: Boolean(row.hidden),
    playable: classification.playable,
    kind: classification.kind,
    protocol: classification.protocol,
    unsupportedReason: classification.reason,
  };
}

function formatPlaylist(row) {
  if (!row) return null;
  return {
    id: row.id,
    name: row.name,
    url: row.url,
    epgUrl: row.epg_url || '',
    createdAt: row.created_at,
    updatedAt: row.updated_at,
    lastError: row.last_error || '',
    lastErrorCode: row.last_error_code || '',
    lastAttemptAt: row.last_attempt_at,
    epgUpdatedAt: row.epg_updated_at,
    epgLastError: row.epg_last_error || '',
    epgLastAttemptAt: row.epg_last_attempt_at,
    channelCount: Number(row.channel_count_live ?? row.channel_count ?? 0),
    favoriteCount: Number(row.favorite_count ?? 0),
    epgProgramCount: Number(row.epg_program_count ?? 0),
  };
}

function cleanName(value, fallback, maxLength = 100) {
  const text = String(value == null ? '' : value).replace(/\s+/g, ' ').trim();
  return (text || fallback).slice(0, maxLength);
}

function defaultPlaylistName(url) {
  try {
    const parsed = new URL(url);
    const tail = parsed.pathname.split('/').filter(Boolean).pop() || '';
    return `IPTV · ${parsed.hostname}${tail && !/^interface\.m3u$/i.test(tail) ? `/${tail}` : ''}`.slice(0, 80);
  } catch {
    return 'IPTV';
  }
}

function normalizeForSearch(value) {
  return String(value == null ? '' : value).normalize('NFKC').toLowerCase();
}

function createIptvService(options = {}) {
  const dbPath = options.dbPath;
  const cacheDir = options.cacheDir;
  const fetchImpl = options.fetchImpl || ((...args) => fetch(...args));
  const now = options.now || (() => Date.now());
  const logger = options.logger || console;
  const store = new IptvStore(dbPath);
  if (cacheDir) fs.mkdirSync(cacheDir, { recursive: true });

  const playlistInFlight = new Map();
  const epgInFlight = new Map();
  const epgScheduled = new Set();
  const timers = new Set();
  let interval = null;
  let autoBusy = false;
  let disposed = false;

  function cachePath(playlistId) {
    return path.join(cacheDir, `${String(playlistId).replace(/[^a-zA-Z0-9_-]/g, '_')}.m3u`);
  }

  function writeCache(playlistId, text) {
    if (!cacheDir) return;
    try { fs.writeFileSync(cachePath(playlistId), text, 'utf8'); } catch (error) { logger.warn?.('[iptv] could not cache playlist:', error?.message); }
  }

  function readCache(playlistId) {
    if (!cacheDir) return null;
    try { return fs.readFileSync(cachePath(playlistId), 'utf8'); } catch { return null; }
  }

  function requirePlaylist(id) {
    const playlist = store.getPlaylist(String(id || ''));
    if (!playlist) throw iptvError('NOT_FOUND', 'Subscription not found.');
    return playlist;
  }

  function scheduleEpgRefresh(id) {
    if (disposed || epgScheduled.has(id) || epgInFlight.has(id)) return;
    const playlist = store.getPlaylist(id);
    if (!playlist?.epg_url) return;
    epgScheduled.add(id);
    const timer = setTimeout(() => {
      timers.delete(timer);
      epgScheduled.delete(id);
      if (disposed) return;
      refreshEpg(id).catch((error) => logger.warn?.('[iptv] background EPG refresh failed:', error?.message));
    }, 60);
    timers.add(timer);
  }

  /* ---------- playlists ---------- */

  function listPlaylists() {
    return { ok: true, playlists: store.listPlaylists().map(formatPlaylist) };
  }

  async function addPlaylist(input = {}) {
    const url = validateHttpUrl(input.url, 'Playlist URL');
    const name = cleanName(input.name, defaultPlaylistName(url));
    const manualEpg = input.epgUrl != null && String(input.epgUrl).trim() ? validateHttpUrl(input.epgUrl, 'EPG URL') : null;
    if (store.findPlaylistByUrl(url)) {
      throw iptvError('DUPLICATE', 'This playlist URL is already subscribed.');
    }
    const fetched = await fetchResource(url, { timeoutMs: M3U_TIMEOUT_MS, maxBytes: M3U_MAX_BYTES, fetchImpl, label: 'Playlist' });
    const parsed = parseM3uText(fetched.text);
    const epgUrl = manualEpg || parsed.epgUrl || null;
    const id = crypto.randomUUID();
    const timestamp = now();
    store.insertPlaylist({
      id,
      name,
      url,
      epgUrl,
      createdAt: timestamp,
      updatedAt: timestamp,
      lastAttemptAt: timestamp,
    });
    try {
      store.replaceChannels(id, parsed.channels);
      writeCache(id, fetched.text);
    } catch (error) {
      store.deletePlaylist(id);
      throw error;
    }
    if (epgUrl) scheduleEpgRefresh(id);
    return { ok: true, playlist: formatPlaylist(store.getPlaylist(id)), epgQueued: Boolean(epgUrl) };
  }

  async function updatePlaylist(id, patch = {}) {
    const playlist = requirePlaylist(id);
    const fields = {};
    if (patch.name !== undefined) fields.name = cleanName(patch.name, playlist.name);

    let epgUrl = playlist.epg_url || null;
    if (patch.epgUrl !== undefined) {
      const raw = String(patch.epgUrl == null ? '' : patch.epgUrl).trim();
      epgUrl = raw ? validateHttpUrl(raw, 'EPG URL') : null;
      if (epgUrl !== (playlist.epg_url || null)) fields.epg_url = epgUrl;
    }

    let urlChanged = false;
    let parsedNew = null;
    let fetchedNew = null;
    if (patch.url !== undefined) {
      const url = validateHttpUrl(patch.url, 'Playlist URL');
      if (url !== playlist.url) {
        const duplicate = store.findPlaylistByUrl(url);
        if (duplicate && duplicate.id !== playlist.id) throw iptvError('DUPLICATE', 'This playlist URL is already subscribed.');
        fetchedNew = await fetchResource(url, { timeoutMs: M3U_TIMEOUT_MS, maxBytes: M3U_MAX_BYTES, fetchImpl, label: 'Playlist' });
        parsedNew = parseM3uText(fetchedNew.text);
        urlChanged = true;
        fields.url = url;
        if (patch.epgUrl === undefined && !epgUrl && parsedNew.epgUrl) {
          epgUrl = parsedNew.epgUrl;
          fields.epg_url = epgUrl;
        }
      }
    }

    if (Object.keys(fields).length) store.updatePlaylist(playlist.id, fields);
    if (urlChanged) {
      store.replaceChannels(playlist.id, parsedNew.channels);
      writeCache(playlist.id, fetchedNew.text);
      store.updatePlaylist(playlist.id, { updated_at: now(), last_error: null, last_error_code: null, last_attempt_at: now() });
    }
    const epgChanged = fields.epg_url !== undefined;
    if (epgUrl && (epgChanged || urlChanged)) {
      store.updatePlaylist(playlist.id, { epg_last_error: null });
      scheduleEpgRefresh(playlist.id);
    }
    return { ok: true, playlist: formatPlaylist(store.getPlaylist(playlist.id)), refreshed: urlChanged, epgQueued: Boolean(epgUrl && (epgChanged || urlChanged)) };
  }

  async function refreshPlaylist(id) {
    const playlist = requirePlaylist(id);
    if (playlistInFlight.has(playlist.id)) return playlistInFlight.get(playlist.id);
    const task = (async () => {
      const attemptAt = now();
      store.updatePlaylist(playlist.id, { last_attempt_at: attemptAt });
      try {
        const fetched = await fetchResource(playlist.url, { timeoutMs: M3U_TIMEOUT_MS, maxBytes: M3U_MAX_BYTES, fetchImpl, label: 'Playlist' });
        const parsed = parseM3uText(fetched.text);
        const counts = store.replaceChannels(playlist.id, parsed.channels);
        writeCache(playlist.id, fetched.text);
        const fields = { updated_at: now(), last_error: null, last_error_code: null };
        if (!playlist.epg_url && parsed.epgUrl) fields.epg_url = parsed.epgUrl;
        store.updatePlaylist(playlist.id, fields);
        const requiresEpg = Boolean(fields.epg_url || playlist.epg_url);
        if (requiresEpg) scheduleEpgRefresh(playlist.id);
        return { ok: true, playlist: formatPlaylist(store.getPlaylist(playlist.id)), counts, epgQueued: requiresEpg };
      } catch (error) {
        // Keep the existing channels/guide untouched; offline startup still works.
        if (store.countChannels(playlist.id, true) === 0) {
          const cached = readCache(playlist.id);
          if (cached) {
            try {
              const parsed = parseM3uText(cached);
              store.replaceChannels(playlist.id, parsed.channels);
            } catch {}
          }
        }
        store.updatePlaylist(playlist.id, {
          last_error: String(error?.message || error).slice(0, 500),
          last_error_code: error?.code || 'INTERNAL',
        });
        throw error;
      }
    })();
    playlistInFlight.set(playlist.id, task);
    try {
      return await task;
    } catch (error) {
      return publicError(error, { playlist: formatPlaylist(store.getPlaylist(playlist.id)) });
    } finally {
      playlistInFlight.delete(playlist.id);
    }
  }

  function removePlaylist(id) {
    const playlist = requirePlaylist(id);
    store.deletePlaylist(playlist.id);
    if (cacheDir) { try { fs.unlinkSync(cachePath(playlist.id)); } catch {} }
    return { ok: true, removed: playlist.id };
  }

  /* ---------- EPG ---------- */

  async function refreshEpg(id) {
    const playlist = requirePlaylist(id);
    if (!playlist.epg_url) throw iptvError('NO_EPG', 'No EPG URL is configured for this subscription.');
    if (epgInFlight.has(playlist.id)) return epgInFlight.get(playlist.id);
    const task = (async () => {
      store.updatePlaylist(playlist.id, { epg_last_attempt_at: now() });
      try {
        const fetched = await fetchResource(playlist.epg_url, {
          timeoutMs: EPG_TIMEOUT_MS,
          maxBytes: EPG_MAX_BYTES,
          fetchImpl,
          label: 'EPG',
          accept: 'application/xml,text/xml,*/*',
        });
        const trimmed = fetched.text.replace(/^\uFEFF/, '').trimStart();
        if (!trimmed.startsWith('<') || !/<tv[\s>]/i.test(trimmed.slice(0, 4000))) {
          const hint = messageFromBody(fetched.text, '');
          throw iptvError('INVALID_EPG', hint && !hint.startsWith('<?xml') ? `EPG server did not return XMLTV: ${hint}` : 'EPG response is not an XMLTV guide.');
        }
        const guide = parseXmltv(fetched.text, { now: now() });
        const result = store.replaceEpg(playlist.id, guide);
        store.updatePlaylist(playlist.id, { epg_updated_at: now(), epg_last_error: null });
        return { ok: true, playlist: formatPlaylist(store.getPlaylist(playlist.id)), guide: { ...result, skipped: guide.skipped } };
      } catch (error) {
        // Old guide rows stay in place when a refresh fails.
        store.updatePlaylist(playlist.id, { epg_last_error: String(error?.message || error).slice(0, 500) });
        throw error;
      }
    })();
    epgInFlight.set(playlist.id, task);
    try {
      return await task;
    } catch (error) {
      return publicError(error, { playlist: formatPlaylist(store.getPlaylist(playlist.id)) });
    } finally {
      epgInFlight.delete(playlist.id);
    }
  }

  function getNowNext(playlistId, channelId) {
    const channel = store.getChannel(channelId);
    if (!channel) throw iptvError('NOT_FOUND', 'Channel not found.');
    if (playlistId && channel.playlist_id !== String(playlistId)) throw iptvError('NOT_FOUND', 'Channel does not belong to this subscription.');
    const result = store.nowNextForChannel(channel.playlist_id, channel, now());
    return { ok: true, now: now(), ...result };
  }

  function getNowNextBatch(playlistId, channelIds) {
    const ids = Array.isArray(channelIds) ? channelIds.slice(0, 120) : [];
    const items = {};
    const timestamp = now();
    for (const rawId of ids) {
      const channel = store.getChannel(rawId);
      if (!channel || (playlistId && channel.playlist_id !== String(playlistId))) continue;
      const result = store.nowNextForChannel(channel.playlist_id, channel, timestamp);
      items[String(channel.id)] = { current: result.current, next: result.next };
    }
    return { ok: true, now: timestamp, items };
  }

  /* ---------- channels ---------- */

  function listGroups(playlistId) {
    requirePlaylist(playlistId);
    const groups = store.listGroups(String(playlistId)).map((row) => ({ name: row.name, count: Number(row.count) }));
    return { ok: true, groups };
  }

  function listChannels(query = {}) {
    const playlistId = String(query.playlistId || '');
    requirePlaylist(playlistId);
    let rows = store.listChannels(playlistId, { includeHidden: Boolean(query.includeHidden) }).map(formatChannel);
    if (query.group !== undefined && query.group !== null && query.group !== '') {
      rows = rows.filter((channel) => channel.group === query.group);
    }
    if (query.favoritesOnly) rows = rows.filter((channel) => channel.favorite);
    const search = normalizeForSearch(query.search).trim();
    if (search) rows = rows.filter((channel) => normalizeForSearch(channel.name).includes(search) || normalizeForSearch(channel.tvgName).includes(search));
    // Favourites first, then playlist order (the DB already orders this way, the
    // explicit sort keeps the guarantee after client-side filters).
    rows.sort((a, b) => Number(b.favorite) - Number(a.favorite) || a.sortOrder - b.sortOrder || a.id - b.id);
    const total = rows.length;
    const offset = Number.isFinite(Number(query.offset)) ? Math.max(0, Math.trunc(Number(query.offset))) : 0;
    const limit = Number.isFinite(Number(query.limit)) ? Math.max(0, Math.trunc(Number(query.limit))) : 0;
    const channels = limit > 0 ? rows.slice(offset, offset + limit) : rows.slice(offset);
    return { ok: true, total, channels };
  }

  function setFavorite(channelId, fav) {
    const channel = store.setFavorite(channelId, Boolean(fav));
    if (!channel) throw iptvError('NOT_FOUND', 'Channel not found.');
    return { ok: true, channel: formatChannel(channel) };
  }

  function setHidden(channelId, hidden) {
    const playlistBefore = store.getChannel(channelId);
    const channel = store.setHidden(channelId, Boolean(hidden));
    if (!channel) throw iptvError('NOT_FOUND', 'Channel not found.');
    if (playlistBefore) store.updatePlaylist(playlistBefore.playlist_id, { channel_count: store.countChannels(playlistBefore.playlist_id, false) });
    return { ok: true, channel: formatChannel(channel) };
  }

  /* ---------- settings ---------- */

  function getSettings() {
    const stored = store.getAllSettings();
    const settings = { ...DEFAULT_SETTINGS };
    const refreshHours = Number(stored.refreshHours);
    if (Number.isFinite(refreshHours) && refreshHours >= 1 && refreshHours <= 168) settings.refreshHours = refreshHours;
    const epgRefreshHours = Number(stored.epgRefreshHours);
    if (Number.isFinite(epgRefreshHours) && epgRefreshHours >= 1 && epgRefreshHours <= 168) settings.epgRefreshHours = epgRefreshHours;
    if (typeof stored.lastPlaylistId === 'string' || stored.lastPlaylistId === null) settings.lastPlaylistId = stored.lastPlaylistId ?? null;
    if (typeof stored.lastGroup === 'string' || stored.lastGroup === null) settings.lastGroup = stored.lastGroup ?? null;
    if (stored.lastChannelId !== null && stored.lastChannelId !== undefined && Number.isFinite(Number(stored.lastChannelId))) settings.lastChannelId = Number(stored.lastChannelId);
    if (typeof stored.muted === 'boolean') settings.muted = stored.muted;
    return { ok: true, settings };
  }

  function setSettings(patch = {}) {
    if (!patch || typeof patch !== 'object') return getSettings();
    if (patch.refreshHours !== undefined) {
      const value = Number(patch.refreshHours);
      if (!Number.isFinite(value) || value < 1 || value > 168) throw iptvError('INVALID_SETTING', 'refreshHours must be between 1 and 168.');
      store.setSetting('refreshHours', value);
    }
    if (patch.epgRefreshHours !== undefined) {
      const value = Number(patch.epgRefreshHours);
      if (!Number.isFinite(value) || value < 1 || value > 168) throw iptvError('INVALID_SETTING', 'epgRefreshHours must be between 1 and 168.');
      store.setSetting('epgRefreshHours', value);
    }
    if (patch.lastPlaylistId !== undefined) {
      if (!(typeof patch.lastPlaylistId === 'string' || patch.lastPlaylistId === null)) throw iptvError('INVALID_SETTING', 'lastPlaylistId must be a string or null.');
      store.setSetting('lastPlaylistId', patch.lastPlaylistId);
    }
    if (patch.lastGroup !== undefined) {
      if (!(typeof patch.lastGroup === 'string' || patch.lastGroup === null)) throw iptvError('INVALID_SETTING', 'lastGroup must be a string or null.');
      store.setSetting('lastGroup', patch.lastGroup);
    }
    if (patch.lastChannelId !== undefined) {
      if (!(patch.lastChannelId === null && true) && !Number.isFinite(Number(patch.lastChannelId))) throw iptvError('INVALID_SETTING', 'lastChannelId must be a number or null.');
      store.setSetting('lastChannelId', patch.lastChannelId === null ? null : Number(patch.lastChannelId));
    }
    if (patch.muted !== undefined) {
      if (typeof patch.muted !== 'boolean') throw iptvError('INVALID_SETTING', 'muted must be a boolean.');
      store.setSetting('muted', patch.muted);
    }
    return getSettings();
  }

  /* ---------- background refresh ---------- */

  async function autoRefreshTick() {
    if (disposed || autoBusy) return { ok: true, skipped: true };
    autoBusy = true;
    const report = [];
    try {
      let settings;
      try { settings = getSettings().settings; } catch { settings = DEFAULT_SETTINGS; }
      const timestamp = now();
      for (const playlist of store.listPlaylists()) {
        if (disposed) break;
        const playlistDue = playlist.last_error
          ? (playlist.last_attempt_at || 0) + FAILURE_BACKOFF_MS <= timestamp
          : (playlist.updated_at || playlist.created_at || 0) + settings.refreshHours * HOUR <= timestamp;
        if (playlistDue && !playlistInFlight.has(playlist.id)) {
          const result = await refreshPlaylist(playlist.id);
          report.push({ playlistId: playlist.id, playlist: result.ok ? 'refreshed' : `failed:${result.code}` });
          if (!result.ok && result.code === 'INITIALIZING') continue;
        }
        if (playlist.epg_url && !epgInFlight.has(playlist.id) && !epgScheduled.has(playlist.id)) {
          // Re-read the row: refreshPlaylist may have just updated timestamps/errors.
          const fresh = store.getPlaylist(playlist.id);
          const epgDue = fresh?.epg_last_error
            ? (fresh.epg_last_attempt_at || 0) + FAILURE_BACKOFF_MS <= timestamp
            : (fresh?.epg_updated_at || 0) + settings.epgRefreshHours * HOUR <= timestamp;
          if (epgDue && !disposed) {
            const result = await refreshEpg(playlist.id);
            report.push({ playlistId: playlist.id, epg: result.ok ? 'refreshed' : `failed:${result.code}` });
          }
        }
      }
      return { ok: true, report };
    } finally {
      autoBusy = false;
    }
  }

  function startAutoRefresh() {
    if (interval) return;
    const firstTimer = setTimeout(() => {
      timers.delete(firstTimer);
      autoRefreshTick().catch((error) => logger.warn?.('[iptv] auto refresh failed:', error?.message));
    }, AUTO_FIRST_DELAY_MS);
    firstTimer.unref?.();
    timers.add(firstTimer);
    interval = setInterval(() => {
      autoRefreshTick().catch((error) => logger.warn?.('[iptv] auto refresh failed:', error?.message));
    }, AUTO_TICK_MS);
    interval.unref?.();
  }

  function stopAutoRefresh() {
    if (interval) { clearInterval(interval); interval = null; }
    for (const timer of timers) clearTimeout(timer);
    timers.clear();
    epgScheduled.clear();
  }

  function dispose() {
    disposed = true;
    stopAutoRefresh();
    store.close();
  }

  if (options.autoRefresh !== false) startAutoRefresh();

  // Public service surface: every method resolves to either a result object
  // with ok:true or a structured { ok:false, code, message } (never throws).
  const guard = (fn) => (...args) => {
    try {
      const result = fn(...args);
      if (result && typeof result.then === 'function') return result.catch((error) => publicError(error));
      return result;
    } catch (error) {
      return publicError(error);
    }
  };

  return {
    store,
    listPlaylists: guard(listPlaylists),
    addPlaylist: guard(addPlaylist),
    updatePlaylist: guard(updatePlaylist),
    refreshPlaylist: guard(refreshPlaylist),
    removePlaylist: guard(removePlaylist),
    refreshEpg: guard(refreshEpg),
    listGroups: guard(listGroups),
    listChannels: guard(listChannels),
    setFavorite: guard(setFavorite),
    setHidden: guard(setHidden),
    getNowNext: guard(getNowNext),
    getNowNextBatch: guard(getNowNextBatch),
    getSettings: guard(getSettings),
    setSettings: guard(setSettings),
    autoRefreshTick: guard(autoRefreshTick),
    dispose,
  };
}

function registerIptvIpc({ app, ipcMain, fetchImpl, autoRefresh = true }) {
  const userData = app.getPath('userData');
  const service = createIptvService({
    dbPath: path.join(userData, 'iptv.db'),
    cacheDir: path.join(userData, 'iptv'),
    fetchImpl,
    autoRefresh,
  });

  const handlers = {
    'iptv:playlists:list': () => service.listPlaylists(),
    'iptv:playlists:add': (input) => service.addPlaylist(sanitizePlaylistInput(input)),
    'iptv:playlists:update': (id, patch) => service.updatePlaylist(id, sanitizePlaylistPatch(patch)),
    'iptv:playlists:refresh': (id) => service.refreshPlaylist(id),
    'iptv:playlists:remove': (id) => service.removePlaylist(id),
    'iptv:groups:list': (playlistId) => service.listGroups(playlistId),
    'iptv:channels:list': (query) => service.listChannels(sanitizeChannelQuery(query)),
    'iptv:channels:favorite': (channelId, fav) => service.setFavorite(channelId, fav),
    'iptv:channels:hidden': (channelId, hidden) => service.setHidden(channelId, hidden),
    'iptv:epg:nowNext': (playlistId, channelId) => service.getNowNext(playlistId, channelId),
    'iptv:epg:nowNextBatch': (playlistId, channelIds) => service.getNowNextBatch(playlistId, channelIds),
    'iptv:epg:refresh': (playlistId) => service.refreshEpg(playlistId),
    'iptv:settings:get': () => service.getSettings(),
    'iptv:settings:set': (patch) => service.setSettings(sanitizeSettingsPatch(patch)),
  };

  for (const [channel, handler] of Object.entries(handlers)) {
    ipcMain.handle(channel, async (_event, ...args) => {
      try {
        return await handler(...args);
      } catch (error) {
        return publicError(error);
      }
    });
  }

  return {
    service,
    dispose() {
      for (const channel of Object.keys(handlers)) {
        try { ipcMain.removeHandler(channel); } catch {}
      }
      service.dispose();
    },
  };
}

function sanitizePlaylistInput(input) {
  const source = input && typeof input === 'object' ? input : {};
  return {
    name: typeof source.name === 'string' ? source.name : '',
    url: typeof source.url === 'string' ? source.url : '',
    epgUrl: typeof source.epgUrl === 'string' ? source.epgUrl : '',
  };
}

function sanitizePlaylistPatch(patch) {
  const source = patch && typeof patch === 'object' ? patch : {};
  const clean = {};
  if (typeof source.name === 'string') clean.name = source.name;
  if (typeof source.url === 'string') clean.url = source.url;
  if (source.epgUrl === null || typeof source.epgUrl === 'string') clean.epgUrl = source.epgUrl;
  return clean;
}

function sanitizeChannelQuery(query) {
  const source = query && typeof query === 'object' ? query : {};
  return {
    playlistId: typeof source.playlistId === 'string' ? source.playlistId : '',
    group: typeof source.group === 'string' ? source.group : undefined,
    search: typeof source.search === 'string' ? source.search : '',
    favoritesOnly: Boolean(source.favoritesOnly),
    includeHidden: Boolean(source.includeHidden),
    limit: Number.isFinite(Number(source.limit)) ? Number(source.limit) : 0,
    offset: Number.isFinite(Number(source.offset)) ? Number(source.offset) : 0,
  };
}

function sanitizeSettingsPatch(patch) {
  const source = patch && typeof patch === 'object' ? patch : {};
  const clean = {};
  for (const key of ['refreshHours', 'epgRefreshHours', 'lastPlaylistId', 'lastGroup', 'lastChannelId', 'muted']) {
    if (key in source) clean[key] = source[key];
  }
  return clean;
}

module.exports = {
  createIptvService,
  registerIptvIpc,
  fetchResource,
  parseM3uText,
  classifyChannelUrl,
  parseRetryAfter,
  validateHttpUrl,
  publicError,
  defaultPlaylistName,
  DEFAULT_SETTINGS,
};
