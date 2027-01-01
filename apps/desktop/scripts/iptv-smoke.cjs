'use strict';

/*
 * IPTV smoke test against a real (or mock) subscription URL.
 *
 *   node scripts/iptv-smoke.cjs --url "http://host:1905/interface.m3u?relay=2" [--epg "http://host:1905/playback.xml"]
 *                               [--db "C:\\path\\to\\userData"] [--keep] [--timeout 120000]
 *
 * With --db the subscription is written to <db>/iptv.db (the Electron userData
 * folder, e.g. %APPDATA%/Relay TV) and kept there; without it a throwaway temp
 * database is used and removed afterwards. No URL is hardcoded in this script.
 */

const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { createIptvService } = require('../electron/iptv.cjs');

function arg(name, fallback = null) {
  const index = process.argv.indexOf(name);
  return index >= 0 && process.argv[index + 1] ? process.argv[index + 1] : fallback;
}
const has = (name) => process.argv.includes(name);

const url = arg('--url');
const epgArg = arg('--epg', '');
const keep = has('--keep');
const dbRoot = arg('--db') || fs.mkdtempSync(path.join(os.tmpdir(), 'relay-iptv-smoke-'));
const timeoutMs = Number(arg('--timeout', '120000')) || 120000;

if (!url) {
  console.error('Usage: node scripts/iptv-smoke.cjs --url <m3u-url> [--epg <xmltv-url>] [--db <userData-dir>] [--keep]');
  process.exit(2);
}

async function main() {
  const service = createIptvService({
    dbPath: path.join(dbRoot, 'iptv.db'),
    cacheDir: path.join(dbRoot, 'iptv'),
    autoRefresh: false,
    logger: { warn() {} },
  });
  try {
    let playlists = service.listPlaylists().playlists;
    const existing = playlists.find((playlist) => playlist.url === url);
    let playlistId;
    if (existing) {
      playlistId = existing.id;
      console.log('[smoke] subscription already stored:', playlistId);
      const refreshed = await service.refreshPlaylist(playlistId);
      console.log('[smoke] refresh:', refreshed.ok ? `ok, ${refreshed.counts?.total} channels` : `${refreshed.code}: ${refreshed.message}`);
    } else {
      const startedAt = Date.now();
      const added = await service.addPlaylist({ name: arg('--name', ''), url, epgUrl: epgArg });
      if (!added.ok) {
        console.error(`[smoke] add failed after ${Date.now() - startedAt}ms: ${added.code} — ${added.message}`);
        if (added.retryAfter) console.error(`[smoke] retryAfter=${added.retryAfter}s`);
        process.exitCode = 1;
        return;
      }
      playlistId = added.playlist.id;
      console.log(`[smoke] add ok in ${Date.now() - startedAt}ms: ${added.playlist.name} · ${added.playlist.channelCount} channels · epg=${added.playlist.epgUrl || 'none'}`);
    }

    const startedAt = Date.now();
    let epgResult = null;
    while (Date.now() - startedAt < timeoutMs) {
      const playlist = service.listPlaylists().playlists.find((item) => item.id === playlistId);
      if (playlist?.epgLastError) { epgResult = { ok: false, message: playlist.epgLastError }; break; }
      if (playlist?.epgProgramCount > 0 || !playlist?.epgUrl) { epgResult = { ok: true, playlist }; break; }
      await new Promise((resolve) => setTimeout(resolve, 500));
    }

    const playlist = service.listPlaylists().playlists.find((item) => item.id === playlistId);
    const groups = service.listGroups(playlistId).groups;
    const channels = service.listChannels({ playlistId }).channels;
    console.log(`[smoke] library: ${channels.length} channels · ${groups.length} groups · ${playlist?.epgProgramCount ?? 0} EPG programmes (${Date.now() - startedAt}ms after add)`);
    console.log('[smoke] groups:', groups.slice(0, 12).map((group) => `${group.name}(${group.count})`).join(', '), groups.length > 12 ? '…' : '');
    console.log('[smoke] protocols:', channels.reduce((acc, channel) => { const key = `${channel.protocol || 'invalid'}:${channel.kind}`; acc[key] = (acc[key] || 0) + 1; return acc; }, {}));
    if (playlist?.epgLastError) console.log('[smoke] EPG error:', playlist.epgLastError);
    else if (epgResult?.ok) console.log(`[smoke] EPG ok: ${playlist?.epgProgramCount} programmes, updated ${playlist?.epgUpdatedAt ? new Date(playlist.epgUpdatedAt).toISOString() : 'n/a'}`);

    let withGuide = 0;
    let withNow = 0;
    const examples = [];
    for (const channel of channels.slice(0, 40)) {
      const info = service.getNowNext(playlistId, channel.id);
      if (info.current || info.next) withGuide += 1;
      if (info.current) withNow += 1;
      if (examples.length < 5 && info.current) examples.push(`${channel.name}: NOW ${info.current.title} | NEXT ${info.next?.title || '—'}`);
    }
    console.log(`[smoke] EPG mapping in first 40 channels: ${withGuide} matched, ${withNow} with a current programme`);
    for (const line of examples) console.log('   ', line);

    // Never bulk-probe streams here: only report the first playable user-selectable channel URL shape.
    const sample = channels.find((channel) => channel.playable);
    if (sample) console.log(`[smoke] sample playable channel (not requested): ${sample.name} · ${sample.kind} · ${new URL(sample.url).origin}${new URL(sample.url).pathname}`);
    console.log(`[smoke] database: ${path.join(dbRoot, 'iptv.db')}${keep || arg('--db') ? ' (kept)' : ' (temporary)'}`);
  } finally {
    service.dispose();
    if (!keep && !arg('--db')) fs.rmSync(dbRoot, { recursive: true, force: true });
  }
}

main().catch((error) => { console.error('[smoke] fatal:', error); process.exit(1); });
