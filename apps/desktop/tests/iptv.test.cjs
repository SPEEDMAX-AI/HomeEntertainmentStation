'use strict';

/*
 * IPTV backend regression tests (node --test tests/iptv.test.cjs).
 * No Electron needed: node:sqlite, iptv-playlist-parser and saxes run in plain Node 24.
 */

const test = require('node:test');
const assert = require('node:assert/strict');
const http = require('node:http');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');

const { IptvStore } = require('../electron/iptv-db.cjs');
const { parseXmltv, parseXmltvTime } = require('../electron/iptv-epg.cjs');
const {
  createIptvService,
  fetchResource,
  parseM3uText,
  classifyChannelUrl,
  parseRetryAfter,
  validateHttpUrl,
} = require('../electron/iptv.cjs');

function tempDir(prefix = 'relay-iptv-test-') {
  return fs.mkdtempSync(path.join(os.tmpdir(), prefix));
}

async function startServer(handler) {
  const server = http.createServer(handler);
  await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
  const { port } = server.address();
  return {
    url: `http://127.0.0.1:${port}`,
    close: () => new Promise((resolve) => server.close(resolve)),
  };
}

async function waitFor(check, timeoutMs = 3000) {
  const started = Date.now();
  for (;;) {
    const value = await check();
    if (value) return value;
    if (Date.now() - started > timeoutMs) throw new Error('waitFor timed out');
    await new Promise((resolve) => setTimeout(resolve, 25));
  }
}

const MOCK_M3U = `\uFEFF#EXTM3U x-tvg-url="/epg.xml"\r
#EXTINF:-1 tvg-id="cctv1" tvg-name="CCTV-1" tvg-logo="http://example.invalid/logo1.png" group-title="News",CCTV-1 综合\r
http://example.invalid/live/cctv1.m3u8?token=abc&relay=2\r
#EXTINF:-1 tvg-id="sport1" tvg-name="Sport One" group-title="Sports",Sport One HD\r
http://example.invalid/live/sport1.m3u8|User-Agent=Foo\r
#EXTINF:-1 tvg-id="rts1" group-title="",RTMP Channel\r
rtmp://example.invalid/live/rts1\r
#EXTINF:-1 tvg-id="movie1" tvg-name="Movie One" group-title="Movies",Movie One\r
http://example.invalid/vod/movie1.mp4\r
#EXTINF:-1 tvg-id="dup" group-title="News",Duplicate URL\r
http://example.invalid/live/cctv1.m3u8?token=abc&relay=2\r
`;

function mockEpg({ nowMs, cctvTitle = 'Evening News', sportTitle = 'Live Match' } = {}) {
  // Programme windows are built relative to the injected clock so "now" always
  // falls inside the first programme, with the second one following it.
  const fmt = (ms, offsetMinutes) => {
    const date = new Date(ms + offsetMinutes * 60 * 1000);
    const pad = (value) => String(value).padStart(2, '0');
    return `${date.getUTCFullYear()}${pad(date.getUTCMonth() + 1)}${pad(date.getUTCDate())}${pad(date.getUTCHours())}${pad(date.getUTCMinutes())}${pad(date.getUTCSeconds())} +0000`;
  };
  return `<?xml version="1.0" encoding="UTF-8"?>
<tv>
  <channel id="cctv1"><display-name lang="zh">CCTV-1 综合</display-name></channel>
  <channel id="sport1"><display-name>Sport One HD</display-name></channel>
  <programme start="${fmt(nowMs, -20)}" stop="${fmt(nowMs, 40)}" channel="cctv1"><title lang="zh">${cctvTitle}</title><desc>News description</desc></programme>
  <programme start="${fmt(nowMs, 40)}" stop="${fmt(nowMs, 100)}" channel="cctv1"><title>Late Show</title></programme>
  <programme start="${fmt(nowMs, -10)}" stop="${fmt(nowMs, 50)}" channel="sport1"><title>${sportTitle}</title></programme>
  <programme start="${fmt(nowMs, 50)}" stop="${fmt(nowMs, 110)}" channel="sport1"><title>Extra Time</title></programme>
</tv>`;
}

test('XMLTV timestamps are converted to UTC regardless of machine timezone', () => {
  assert.equal(parseXmltvTime('20261231193000 +0800'), Date.UTC(2026, 11, 31, 11, 30, 0));
  assert.equal(parseXmltvTime('20261231193000 +08:00'), Date.UTC(2026, 11, 31, 11, 30, 0));
  assert.equal(parseXmltvTime('20261231063000 -0500'), Date.UTC(2026, 11, 31, 11, 30, 0));
  assert.equal(parseXmltvTime('20261231113000'), Date.UTC(2026, 11, 31, 11, 30, 0));
  assert.equal(parseXmltvTime('20261231193000+0800'), Date.UTC(2026, 11, 31, 11, 30, 0));
  assert.equal(parseXmltvTime('202612311130'), Date.UTC(2026, 11, 31, 11, 30, 0));
  assert.equal(parseXmltvTime('not a date'), null);
  assert.equal(parseXmltvTime('20261331113000 +0800'), null);
  assert.equal(parseXmltvTime(''), null);
  assert.equal(parseXmltvTime(undefined), null);
});

test('XMLTV parser handles channels, programmes, timezone offsets and broken rows', () => {
  const now = Date.UTC(2026, 11, 31, 12, 0, 0);
  const xml = `\uFEFF<?xml version="1.0" encoding="UTF-8"?>
<tv>
  <channel id="CCTV1综合"><display-name lang="zh">CCTV1综合</display-name><icon src="x"/></channel>
  <channel id="CCTV2"><display-name>CCTV-2 财经</display-name></channel>
  <programme start="20261231193000 +0800" stop="20261231203000 +0800" channel="CCTV1综合">
    <title lang="zh">新闻联播</title><desc>19:00 UTC+8 = 11:00 UTC</desc>
  </programme>
  <programme start="20261231070000 -0500" stop="20261231080000 -0500" channel="CCTV2">
    <title>Morning Show</title>
  </programme>
  <programme start="20261231110000" stop="20261231120000" channel="CCTV1综合">
    <title>No Offset Means UTC</title>
  </programme>
  <programme start="garbage" stop="20261231120000 +0800" channel="CCTV2"><title>Bad</title></programme>
  <programme start="20261231120000 +0800" stop="20261231110000 +0800" channel="CCTV2"><title>Stop Before Start</title></programme>
  <programme start="20250101000000 +0800" stop="20250101010000 +0800" channel="CCTV2"><title>Ancient</title></programme>
</tv>`;
  const guide = parseXmltv(xml, { now, lookbackMs: 12 * 3600 * 1000, futureMs: 14 * 24 * 3600 * 1000 });
  assert.equal(guide.channels.length, 2);
  assert.deepEqual(guide.channels.map((channel) => channel.id).sort(), ['CCTV1综合', 'CCTV2']);
  assert.equal(guide.skipped, 3);
  assert.equal(guide.programs.length, 3);
  const news = guide.programs.find((program) => program.title === '新闻联播');
  assert.equal(news.start, Date.UTC(2026, 11, 31, 11, 30, 0));
  assert.equal(news.stop, Date.UTC(2026, 11, 31, 12, 30, 0));
  assert.equal(news.description, '19:00 UTC+8 = 11:00 UTC');
  const morning = guide.programs.find((program) => program.title === 'Morning Show');
  assert.equal(morning.start, Date.UTC(2026, 11, 31, 12, 0, 0));
  const utc = guide.programs.find((program) => program.title === 'No Offset Means UTC');
  assert.equal(utc.start, Date.UTC(2026, 11, 31, 11, 0, 0));
  assert.ok(guide.programs.every((program) => program.stop > program.start));
});

test('XMLTV parser rejects non-TV / malformed documents', () => {
  assert.throws(() => parseXmltv('{"error":"nope"}'), /EPG XML/);
  assert.throws(() => parseXmltv('<html><body>no</body></html>'), /Unexpected XMLTV root|EPG XML/);
  assert.throws(() => parseXmltv('<tv><programme></tv>'), /EPG XML/);
  assert.throws(() => parseXmltv(''), /EPG XML/);
});

test('M3U parser keeps raw query parameters, strips BOM/CRLF/pipe options and drops duplicates', () => {
  const parsed = parseM3uText(MOCK_M3U);
  assert.equal(parsed.channels.length, 4);
  assert.equal(parsed.channels[0].url, 'http://example.invalid/live/cctv1.m3u8?token=abc&relay=2');
  assert.equal(parsed.channels[0].group, 'News');
  assert.equal(parsed.channels[0].tvgId, 'cctv1');
  assert.equal(parsed.channels[1].url, 'http://example.invalid/live/sport1.m3u8');
  assert.equal(parsed.channels[2].group, '未分组');
  assert.equal(parsed.epgUrl, null, 'relative x-tvg-url is ignored');
  const withEpg = parseM3uText('#EXTM3U x-tvg-url="http://host:1905/playback.xml"\n#EXTINF:-1,One\nhttp://h/1.m3u8\n');
  assert.equal(withEpg.epgUrl, 'http://host:1905/playback.xml');
  assert.throws(() => parseM3uText('{"message":"service is initializing"}'), (error) => error.code === 'INVALID_PLAYLIST' && /service is initializing/.test(error.message));
  assert.throws(() => parseM3uText('#EXTM3U\n#EXTINF:-1,No URL\n'), (error) => error.code === 'EMPTY_PLAYLIST');
});

test('URL validation, Retry-After parsing and protocol classification', () => {
  assert.equal(validateHttpUrl('  http://203.0.113.10:1905/interface.m3u?relay=2  '), 'http://203.0.113.10:1905/interface.m3u?relay=2');
  assert.equal(validateHttpUrl('http://127.0.0.1:1905/playback.xml'), 'http://127.0.0.1:1905/playback.xml');
  for (const bad of ['', 'file:///etc/passwd', 'javascript:alert(1)', 'rtmp://host/live', 'not a url', 'ftp://host/x']) {
    assert.throws(() => validateHttpUrl(bad), (error) => error.code === 'INVALID_URL', bad);
  }
  assert.equal(parseRetryAfter('30'), 30);
  assert.equal(parseRetryAfter('99999'), 600);
  assert.equal(parseRetryAfter('0'), 1);
  assert.equal(parseRetryAfter(null, 30), 30);
  assert.ok(parseRetryAfter(new Date(Date.now() + 12000).toUTCString()) >= 9);

  assert.equal(classifyChannelUrl('http://h/proxy/1.m3u8?x=1').kind, 'hls');
  assert.equal(classifyChannelUrl('http://h/proxy/123').kind, 'hls');
  assert.equal(classifyChannelUrl('http://h/assets/a.mp4').kind, 'native');
  assert.equal(classifyChannelUrl('http://h/a.flv').playable, false);
  assert.equal(classifyChannelUrl('rtmp://h/live').kind, 'unsupported');
  assert.equal(classifyChannelUrl('rtsp://h/live').protocol, 'rtsp');
  assert.equal(classifyChannelUrl('udp://@239.0.0.1:1234').playable, false);
  assert.equal(classifyChannelUrl('not a url').playable, false);
});

test('fetchResource handles 503 + Retry-After, HTTP errors, timeout, size limit and network failures', async (t) => {
  const server = await startServer((req, res) => {
    if (req.url === '/init') {
      res.writeHead(503, { 'Content-Type': 'text/plain', 'Retry-After': '7' });
      res.end('grabbing sources');
    } else if (req.url === '/missing') {
      res.writeHead(404, { 'Content-Type': 'text/plain' });
      res.end('nope');
    } else if (req.url === '/slow') {
      setTimeout(() => { res.writeHead(200); res.end('#EXTM3U'); }, 400);
    } else if (req.url === '/big') {
      res.writeHead(200, { 'Content-Type': 'text/plain' });
      res.end('#EXTM3U\n' + 'x'.repeat(5000));
    } else if (req.url === '/ok') {
      res.writeHead(200, { 'Content-Type': 'text/plain' });
      res.end('#EXTM3U\n');
    }
  });
  t.after(() => server.close());

  await assert.rejects(fetchResource(`${server.url}/init`), (error) => error.code === 'INITIALIZING' && error.extra.retryAfter === 7 && /503/.test(error.message));
  await assert.rejects(fetchResource(`${server.url}/missing`), (error) => error.code === 'HTTP_ERROR' && error.extra.status === 404 && /404/.test(error.message));
  await assert.rejects(fetchResource(`${server.url}/slow`, { timeoutMs: 80 }), (error) => error.code === 'TIMEOUT');
  await assert.rejects(fetchResource(`${server.url}/big`, { maxBytes: 1000 }), (error) => error.code === 'TOO_LARGE');
  await assert.rejects(fetchResource('http://127.0.0.1:1/nothing'), (error) => error.code === 'NETWORK_ERROR');
  await assert.rejects(fetchResource('file:///c:/windows/win.ini'), (error) => error.code === 'INVALID_URL');
  const ok = await fetchResource(`${server.url}/ok`);
  assert.match(ok.text, /^#EXTM3U/);
});

test('store preserves favorite/hidden/sort_order across refresh and orders favourites first', () => {
  const dir = tempDir();
  const store = new IptvStore(path.join(dir, 'iptv.db'));
  store.insertPlaylist({ id: 'p1', name: 'Mock', url: 'http://mock/playlist.m3u?relay=2', epgUrl: 'http://mock/epg.xml', createdAt: 1000, updatedAt: 1000 });
  assert.equal(store.getPlaylist('p1').url, 'http://mock/playlist.m3u?relay=2');

  const channels = [
    { name: 'One', group: 'News', url: 'http://mock/1.m3u8', tvgId: 'one' },
    { name: 'Two', group: 'Sports', url: 'http://mock/2.m3u8', tvgId: 'two' },
    { name: 'Three', group: 'News', url: 'http://mock/3.m3u8', tvgId: 'three' },
  ];
  let result = store.replaceChannels('p1', channels);
  assert.deepEqual(result, { total: 3, added: 3, removed: 0 });
  let rows = store.listChannels('p1');
  assert.deepEqual(rows.map((row) => row.name), ['One', 'Two', 'Three']);

  const two = rows.find((row) => row.name === 'Two');
  const three = rows.find((row) => row.name === 'Three');
  assert.equal(store.setFavorite(two.id, true).favorite, 1);
  assert.equal(store.setHidden(three.id, true).hidden, 1);
  store.db.prepare('UPDATE channels SET sort_order = 99 WHERE id = ?').run(two.id);

  // Refresh: one channel renamed, one added, hidden/favourite rows kept.
  result = store.replaceChannels('p1', [
    { name: 'One Renamed', group: 'News', url: 'http://mock/1.m3u8', tvgId: 'one' },
    { name: 'Two', group: 'Sports', url: 'http://mock/2.m3u8', tvgId: 'two' },
    { name: 'Three', group: 'News', url: 'http://mock/3.m3u8', tvgId: 'three' },
    { name: 'Four', group: 'Kids', url: 'http://mock/4.m3u8', tvgId: 'four' },
  ]);
  assert.deepEqual(result, { total: 4, added: 1, removed: 0 });
  rows = store.listChannels('p1', { includeHidden: true });
  const byUrl = Object.fromEntries(rows.map((row) => [row.url, row]));
  assert.equal(byUrl['http://mock/1.m3u8'].name, 'One Renamed');
  assert.equal(byUrl['http://mock/2.m3u8'].favorite, 1, 'favourite survives refresh');
  assert.equal(byUrl['http://mock/2.m3u8'].sort_order, 99, 'custom sort order survives refresh');
  assert.equal(byUrl['http://mock/3.m3u8'].hidden, 1, 'hidden flag survives refresh');
  assert.equal(byUrl['http://mock/4.m3u8'].sort_order, 3);
  assert.equal(store.countChannels('p1'), 3, 'hidden channel excluded from live count');
  assert.equal(store.countChannels('p1', true), 4);
  assert.equal(store.countFavorites('p1'), 1);

  // Favourites sort first, hidden rows stay hidden unless requested.
  const visible = store.listChannels('p1');
  assert.equal(visible[0].name, 'Two');
  assert.ok(visible.every((row) => row.hidden === 0));
  // Groups keep their first-appearance order in the playlist (min sort_order).
  assert.deepEqual(store.listGroups('p1').map((group) => group.name), ['News', 'Kids', 'Sports']);

  // Channels that disappear from the playlist are deleted (favourite or not).
  result = store.replaceChannels('p1', [
    { name: 'One Renamed', group: 'News', url: 'http://mock/1.m3u8', tvgId: 'one' },
    { name: 'Three', group: 'News', url: 'http://mock/3.m3u8', tvgId: 'three' },
    { name: 'Four', group: 'Kids', url: 'http://mock/4.m3u8', tvgId: 'four' },
  ]);
  assert.deepEqual(result, { total: 3, added: 0, removed: 1 });
  assert.equal(store.countChannels('p1', true), 3);
  assert.equal(store.getChannel(byUrl['http://mock/2.m3u8'].id), null);

  store.deletePlaylist('p1');
  assert.equal(store.getPlaylist('p1'), null);
  assert.equal(store.countChannels('p1', true), 0);
  store.close();
  fs.rmSync(dir, { recursive: true, force: true });
});

test('EPG mapping: tvg-id first, then normalised name, and current/next across timezones', () => {
  const dir = tempDir();
  const store = new IptvStore(path.join(dir, 'iptv.db'));
  store.insertPlaylist({ id: 'p1', name: 'Mock', url: 'http://mock/a.m3u', createdAt: 1 });
  store.replaceChannels('p1', [
    { name: 'CCTV-1 综合 HD', group: 'News', tvgId: 'missing-id', tvgName: 'CCTV-1', url: 'http://mock/a.m3u8' },
    { name: 'Impossible Match', group: 'News', tvgId: 'sport1', tvgName: 'Whatever', url: 'http://mock/b.m3u8' },
    { name: 'No Guide', group: 'News', tvgId: 'zzz', tvgName: 'zzz', url: 'http://mock/c.m3u8' },
  ]);
  const rows = store.listChannels('p1');
  const now = Date.UTC(2026, 11, 31, 12, 0, 0); // 20:00 in +0800
  store.replaceEpg('p1', {
    channels: [
      { id: 'cctv1', displayName: 'CCTV-1 综合' },
      { id: 'sport1', displayName: 'Sport One' },
    ],
    programs: [
      // 19:30–20:30 +0800 = 11:30–12:30 UTC (current at `now`)
      { channelId: 'cctv1', start: parseXmltvTime('20261231193000 +0800'), stop: parseXmltvTime('20261231203000 +0800'), title: '新闻联播', description: 'desc' },
      { channelId: 'cctv1', start: parseXmltvTime('20261231203000 +0800'), stop: parseXmltvTime('20261231213000 +0800'), title: '焦点访谈' },
      { channelId: 'sport1', start: parseXmltvTime('20261231063000 -0500'), stop: parseXmltvTime('20261231073000 -0500'), title: 'Match' },
    ],
  });
  const [first, second, third] = rows;
  const firstInfo = store.nowNextForChannel('p1', first, now);
  assert.equal(firstInfo.epgId, 'cctv1', 'matched by normalised channel name (CCTV-1 综合 HD -> cctv1 / CCTV-1 综合)');
  assert.equal(firstInfo.current.title, '新闻联播');
  assert.equal(firstInfo.current.start, Date.UTC(2026, 11, 31, 11, 30, 0));
  assert.equal(firstInfo.current.stop, Date.UTC(2026, 11, 31, 12, 30, 0));
  assert.equal(firstInfo.next.title, '焦点访谈');
  assert.equal(firstInfo.next.start, Date.UTC(2026, 11, 31, 12, 30, 0));

  const secondInfo = store.nowNextForChannel('p1', second, now);
  assert.equal(secondInfo.epgId, 'sport1', 'tvg-id wins over a non-matching channel name');
  assert.equal(secondInfo.current.title, 'Match');

  const thirdInfo = store.nowNextForChannel('p1', third, now);
  assert.equal(thirdInfo.current, null);
  assert.equal(thirdInfo.next, null);

  // At 21:00 +0800 (13:00 UTC) the first programme has ended: 焦点访谈 is current.
  const later = store.nowNextForChannel('p1', first, Date.UTC(2026, 11, 31, 13, 0, 0));
  assert.equal(later.current.title, '焦点访谈');
  assert.equal(later.next, null);

  store.replaceEpg('p1', { channels: [], programs: [] });
  assert.equal(store.nowNextForChannel('p1', first, now).current, null);
  store.close();
  fs.rmSync(dir, { recursive: true, force: true });
});

test('service end-to-end: add, 503 init, EPG, favourites, refresh failures, backoff and removal', async (t) => {
  const dir = tempDir();
  const clock = { now: Date.UTC(2026, 11, 31, 12, 0, 0) };
  const control = { playlist503: true, playlistFail: false, epgFail: false, m3u: '', hits: { m3u: 0, epg: 0 } };
  let baseUrl = '';
  const server = await startServer((req, res) => {
    const pathname = new URL(req.url, 'http://x').pathname;
    if (pathname === '/interface.m3u') {
      control.hits.m3u += 1;
      if (control.playlist503) {
        res.writeHead(503, { 'Content-Type': 'text/plain', 'Retry-After': '5' });
        res.end('first start'); return;
      }
      if (control.playlistFail) {
        res.writeHead(502, { 'Content-Type': 'text/plain' });
        res.end('bad gateway'); return;
      }
      res.writeHead(200, { 'Content-Type': 'text/plain; charset=utf-8' });
      res.end(control.m3u);
      return;
    }
    if (pathname === '/epg.xml') {
      control.hits.epg += 1;
      if (control.epgFail) {
        res.writeHead(200, { 'Content-Type': 'text/xml' });
        res.end('<tv><programme start="broken"'); return;
      }
      res.writeHead(200, { 'Content-Type': 'text/xml; charset=utf-8' });
      res.end(mockEpg({ nowMs: clock.now }));
      return;
    }
    res.writeHead(404); res.end('not found');
  });
  t.after(() => server.close());
  baseUrl = server.url;
  // x-tvg-url must be absolute so the service picks it up from the header.
  control.m3u = MOCK_M3U.replace('x-tvg-url="/epg.xml"', `x-tvg-url="${server.url}/epg.xml"`).replace(/http:\/\/example\.invalid/g, server.url);

  const service = createIptvService({ dbPath: path.join(dir, 'iptv.db'), cacheDir: path.join(dir, 'cache'), now: () => clock.now, autoRefresh: false, logger: { warn() {} } });
  t.after(() => { service.dispose(); fs.rmSync(dir, { recursive: true, force: true }); });

  // 1. First start: 503 + Retry-After is surfaced as INITIALIZING, nothing stored.
  const init = await service.addPlaylist({ name: 'Mock IPTV', url: `${server.url}/interface.m3u?relay=2`, epgUrl: '' });
  assert.equal(init.ok, false);
  assert.equal(init.code, 'INITIALIZING');
  assert.equal(init.retryAfter, 5);
  assert.match(init.message, /503/);
  assert.equal(service.listPlaylists().playlists.length, 0);
  assert.equal(control.hits.m3u, 1, 'no rapid automatic retries inside the service');

  // 2. Retry succeeds: raw URL with query is stored, channels parsed, EPG queued.
  control.playlist503 = false;
  const added = await service.addPlaylist({ name: 'Mock IPTV', url: `${server.url}/interface.m3u?relay=2`, epgUrl: '' });
  assert.equal(added.ok, true);
  assert.equal(added.playlist.url, `${server.url}/interface.m3u?relay=2`);
  assert.equal(added.playlist.epgUrl, `${server.url}/epg.xml`);
  assert.equal(added.playlist.channelCount, 4);
  assert.equal(added.epgQueued, true);
  assert.ok(fs.existsSync(path.join(dir, 'cache', `${added.playlist.id}.m3u`)), 'raw M3U cached for offline recovery');
  const id = added.playlist.id;

  const duplicate = await service.addPlaylist({ name: 'Again', url: `${server.url}/interface.m3u?relay=2` });
  assert.equal(duplicate.code, 'DUPLICATE');

  // 3. EPG is fetched in the background and now/next resolves.
  await waitFor(() => service.listPlaylists().playlists[0].epgProgramCount === 4);
  const channels = service.listChannels({ playlistId: id }).channels;
  assert.equal(channels.length, 4);
  assert.deepEqual(channels.map((channel) => channel.name), ['CCTV-1 综合', 'Sport One HD', 'RTMP Channel', 'Movie One']);
  assert.equal(channels.find((channel) => channel.name === 'RTMP Channel').playable, false);
  assert.equal(channels.find((channel) => channel.name === 'RTMP Channel').protocol, 'rtmp');
  assert.equal(channels.find((channel) => channel.name === 'Movie One').kind, 'native');
  const cctv = channels.find((channel) => channel.name === 'CCTV-1 综合');
  const nowNext = service.getNowNext(id, cctv.id);
  assert.equal(nowNext.current.title, 'Evening News');
  assert.equal(nowNext.next.title, 'Late Show');
  const batch = service.getNowNextBatch(id, [cctv.id, channels[1].id]);
  assert.equal(batch.items[String(cctv.id)].current.title, 'Evening News');
  assert.equal(batch.items[String(channels[1].id)].next.title, 'Extra Time');

  // Search / group / favourites filters.
  assert.equal(service.listChannels({ playlistId: id, search: 'sport' }).total, 1);
  assert.equal(service.listChannels({ playlistId: id, group: 'News' }).total, 1);
  assert.deepEqual(service.listGroups(id).groups.map((group) => group.name), ['News', 'Sports', '未分组', 'Movies']);

  // 4. Favourite + refresh keeps favourites and ordering.
  const fav = service.setFavorite(cctv.id, true);
  assert.equal(fav.channel.favorite, true);
  clock.now += 60_000;
  const refreshed = await service.refreshPlaylist(id);
  assert.equal(refreshed.ok, true);
  assert.equal(refreshed.playlist.favoriteCount, 1);
  assert.equal(service.listChannels({ playlistId: id }).channels[0].name, 'CCTV-1 综合', 'favourite is pinned to the top after change');
  assert.equal(service.listChannels({ playlistId: id, favoritesOnly: true }).total, 1);
  // Background EPG refresh parses the new clock so current/next still resolve.
  await waitFor(() => service.listPlaylists().playlists[0].epgUpdatedAt >= clock.now);
  assert.equal(service.getNowNext(id, cctv.id).current.title, 'Evening News');

  // 5. M3U refresh failure keeps old channels and records last_error.
  control.playlistFail = true;
  const failed = await service.refreshPlaylist(id);
  assert.equal(failed.ok, false);
  assert.equal(failed.code, 'HTTP_ERROR');
  assert.equal(failed.playlist.lastErrorCode, 'HTTP_ERROR');
  assert.equal(service.listChannels({ playlistId: id }).channels.length, 4);
  assert.equal(service.listChannels({ playlistId: id }).channels[0].favorite, true);

  // Auto refresh backs off for 15 minutes after a failure instead of hammering.
  const hitsBeforeTick = control.hits.m3u;
  const tick1 = await service.autoRefreshTick();
  assert.equal(control.hits.m3u, hitsBeforeTick, 'no retry within the failure backoff window');
  assert.ok(Array.isArray(tick1.report));
  clock.now += 16 * 60 * 1000;
  await service.autoRefreshTick();
  assert.equal(control.hits.m3u, hitsBeforeTick + 1, 'one retry after the backoff window');

  // 6. EPG failure keeps the old guide.
  control.playlistFail = false;
  const epgBefore = service.listPlaylists().playlists[0].epgProgramCount;
  control.epgFail = true;
  const badGuide = await service.refreshEpg(id);
  assert.equal(badGuide.ok, false);
  assert.equal(badGuide.code, 'INVALID_EPG');
  assert.match(service.listPlaylists().playlists[0].epgLastError, /EPG/);
  assert.equal(service.listPlaylists().playlists[0].epgProgramCount, epgBefore);
  assert.equal(service.getNowNext(id, cctv.id).current.title, 'Evening News', 'old guide still serves now/next');

  control.epgFail = false;
  const goodGuide = await service.refreshEpg(id);
  assert.equal(goodGuide.ok, true);
  assert.equal(goodGuide.guide.programs, 4);
  assert.equal(service.listPlaylists().playlists[0].epgLastError, '');

  // 7. Settings are whitelisted and validated.
  assert.equal(service.setSettings({ refreshHours: 12, lastPlaylistId: id }).settings.refreshHours, 12);
  const badSetting = service.setSettings({ refreshHours: 0 });
  assert.equal(badSetting.ok, false);
  assert.equal(badSetting.code, 'INVALID_SETTING');
  assert.equal(service.setSettings({ evil: 'x' }).settings.evil, undefined);

  // 8. Update name/EPG without touching channels.
  const updated = await service.updatePlaylist(id, { name: 'Renamed', url: `${server.url}/interface.m3u?relay=2`, epgUrl: '' });
  assert.equal(updated.ok, true);
  assert.equal(updated.playlist.name, 'Renamed');
  assert.equal(updated.playlist.epgUrl, '');
  assert.equal(updated.playlist.channelCount, 4);

  // 9. Remove deletes channels, guide and cache.
  const removed = service.removePlaylist(id);
  assert.equal(removed.ok, true);
  assert.equal(service.listPlaylists().playlists.length, 0);
  assert.equal(service.listChannels({ playlistId: id }).ok, false);
  assert.equal(fs.existsSync(path.join(dir, 'cache', `${id}.m3u`)), false);
});
