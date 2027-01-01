'use strict';

/*
 * Deterministic IPTV fixture server for local verification of Relay TV's IPTV tab.
 * It is a test utility only — the app never starts or depends on it.
 *
 *   node scripts/iptv-mock-server.cjs --port 4180 --fixtures <dir with h264/hevc HLS + sample.mp4>
 *        [--channels 1200] [--flaky-hits 2]
 *
 * Routes:
 *   GET /mock/playlist.m3u        M3U with playable H.264/HEVC/MP4 channels, error channels and N filler channels
 *   GET /mock/flaky.m3u           returns 503 + Retry-After for the first --flaky-hits requests, then a small playlist
 *   GET /mock/epg.xml             XMLTV in +0800 with current/next programmes for the mock channels
 *   GET /mock/h264.m3u8 etc.      HLS / MP4 fixtures (with permissive CORS for the renderer's hls.js)
 *   GET /mock/error-1034|error-scan|error-copyright|error-500   backend-style failure responses
 *
 * Nothing here is shipped or auto-started by the app. The fixture media files are generated with ffmpeg
 * (see README "IPTV testing").
 */

const http = require('node:http');
const fs = require('node:fs');
const path = require('node:path');

function arg(name, fallback) {
  const index = process.argv.indexOf(name);
  return index >= 0 && process.argv[index + 1] !== undefined ? process.argv[index + 1] : fallback;
}
const port = Number(arg('--port', process.env.IPTV_MOCK_PORT || 4180));
const fixtures = path.resolve(arg('--fixtures', path.join(__dirname, '..', '.cache', 'iptv-mock')));
const fillerCount = Math.max(0, Number(arg('--channels', 1200)));
const flakyHits = Math.max(1, Number(arg('--flaky-hits', 2)));

let flakyRequests = 0;
const stats = { playlist: 0, flaky: 0, epg: 0, media: 0, fillerHits: 0, errors: 0 };

const mime = {
  '.m3u8': 'application/vnd.apple.mpegurl',
  '.ts': 'video/mp2t',
  '.mp4': 'video/mp4',
  '.m4s': 'video/iso.segment',
};

function send(res, status, type, body, extraHeaders = {}) {
  res.writeHead(status, {
    'Content-Type': type,
    'Access-Control-Allow-Origin': '*',
    'Cache-Control': 'no-store',
    ...extraHeaders,
  });
  res.end(body);
}

function baseUrl(req) {
  return `http://${req.headers.host || `127.0.0.1:${port}`}`;
}

function pad(value, length = 2) { return String(value).padStart(length, '0'); }

function formatXmltv(date, offsetMinutes = 480) {
  const shifted = new Date(date.getTime() + offsetMinutes * 60000);
  return `${shifted.getUTCFullYear()}${pad(shifted.getUTCMonth() + 1)}${pad(shifted.getUTCDate())}${pad(shifted.getUTCHours())}${pad(shifted.getUTCMinutes())}${pad(shifted.getUTCSeconds())} +0800`;
}

function playlist(base) {
  const lines = [
    `#EXTM3U x-tvg-url="${base}/mock/epg.xml" catchup="append"`,
    '#EXTINF:-1 tvg-id="mock-h264" tvg-name="Mock H264" tvg-logo="" group-title="Test Lab",Mock H264 测试台',
    `${base}/mock/h264.m3u8?token=demo&relay=2`,
    '#EXTINF:-1 tvg-id="mock-hevc" tvg-name="Mock HEVC" tvg-logo="" group-title="Test Lab",Mock HEVC 测试台',
    `${base}/mock/hevc.m3u8`,
    '#EXTINF:-1 tvg-id="mock-mp4" tvg-name="Mock MP4" tvg-logo="" group-title="Test Lab",Mock MP4 Native',
    `${base}/mock/sample.mp4`,
    '#EXTINF:-1 tvg-id="mock-1034" tvg-name="Error 1034" group-title="Error Lab",Error 1034',
    `${base}/mock/error-1034`,
    '#EXTINF:-1 tvg-id="mock-scan" tvg-name="Anti Probe" group-title="Error Lab",Anti-Probe Pause',
    `${base}/mock/error-scan`,
    '#EXTINF:-1 tvg-id="mock-copyright" tvg-name="Copyright" group-title="Error Lab",Copyright Blocked',
    `${base}/mock/error-copyright`,
    '#EXTINF:-1 tvg-id="mock-500" tvg-name="HTTP 500" group-title="Error Lab",HTTP 500 Channel',
    `${base}/mock/error-500`,
    '#EXTINF:-1 tvg-id="mock-rtmp" tvg-name="RTMP" group-title="Error Lab",RTMP Unsupported',
    'rtmp://127.0.0.1/live/unsupported',
  ];
  const groups = ['Filler A', 'Filler B', 'Filler C', 'Filler D'];
  for (let index = 0; index < fillerCount; index += 1) {
    const name = `Filler Channel ${pad(index + 1, 4)}`;
    lines.push(`#EXTINF:-1 tvg-id="filler-${index + 1}" tvg-name="${name}" group-title="${groups[index % groups.length]}",${name}`);
    lines.push(`${base}/mock/filler/${index + 1}.m3u8`);
  }
  return `${lines.join('\n')}\n`;
}

function flakyPlaylist(base) {
  return [
    '#EXTM3U',
    '#EXTINF:-1 tvg-id="flaky-1" group-title="Flaky",Flaky One',
    `${base}/mock/h264.m3u8`,
    '#EXTINF:-1 tvg-id="flaky-2" group-title="Flaky",Flaky Two',
    `${base}/mock/sample.mp4`,
    '#EXTINF:-1 tvg-id="flaky-3" group-title="Other",Flaky Three',
    `${base}/mock/hevc.m3u8`,
    '',
  ].join('\n');
}

function epg() {
  const now = Date.now();
  const entries = [
    ['mock-h264', 'Mock H264 测试台', 'Mock Morning News', 'Mock Studio Talk'],
    ['mock-hevc', 'Mock HEVC 测试台', 'HEVC Demo Programme', 'HEVC Next Programme'],
    ['mock-mp4', 'Mock MP4 Native', 'MP4 Sample Film', 'MP4 Next Film'],
    ['mock-1034', 'Error 1034', 'Blocked Programme', 'Blocked Next'],
  ];
  const lines = ['<?xml version="1.0" encoding="UTF-8"?>', '<tv generator-info-name="Relay TV mock">'];
  for (const [id, name] of entries) lines.push(`  <channel id="${id}"><display-name>${name}</display-name></channel>`);
  for (const [id, , nowTitle, nextTitle] of entries) {
    lines.push(`  <programme channel="${id}" start="${formatXmltv(new Date(now - 20 * 60000))}" stop="${formatXmltv(new Date(now + 40 * 60000))}"><title>${nowTitle}</title><desc>Mock EPG description for ${id}</desc></programme>`);
    lines.push(`  <programme channel="${id}" start="${formatXmltv(new Date(now + 40 * 60000))}" stop="${formatXmltv(new Date(now + 100 * 60000))}"><title>${nextTitle}</title></programme>`);
  }
  lines.push('</tv>');
  return lines.join('\n');
}

const server = http.createServer((req, res) => {
  const url = new URL(req.url, 'http://mock');
  const pathname = url.pathname;
  const base = baseUrl(req);

  if (pathname === '/mock/playlist.m3u') {
    stats.playlist += 1;
    send(res, 200, 'text/plain; charset=utf-8', playlist(base));
    return;
  }
  if (pathname === '/mock/flaky.m3u') {
    stats.flaky += 1;
    flakyRequests += 1;
    if (flakyRequests <= flakyHits) {
      send(res, 503, 'text/plain; charset=utf-8', 'IPTV service is grabbing sources, try again shortly', { 'Retry-After': '2' });
      return;
    }
    send(res, 200, 'text/plain; charset=utf-8', flakyPlaylist(base));
    return;
  }
  if (pathname === '/mock/epg.xml') {
    stats.epg += 1;
    send(res, 200, 'application/xml; charset=utf-8', epg());
    return;
  }
  if (pathname === '/mock/error-1034') {
    stats.errors += 1;
    send(res, 200, 'application/json; charset=utf-8', JSON.stringify({ error: 'error code: 1034', message: 'error code: 1034' }));
    return;
  }
  if (pathname === '/mock/error-scan') {
    stats.errors += 1;
    send(res, 200, 'application/json; charset=utf-8', JSON.stringify({ error: '体育：短时间内连续请求了 7 个不同频道，疑似播放器批量探测，已暂停解析；停止探测约 5 秒后自动恢复' }));
    return;
  }
  if (pathname === '/mock/error-copyright') {
    stats.errors += 1;
    send(res, 200, 'application/json; charset=utf-8', JSON.stringify({ message: '由于版权原因，该节目暂不支持播放' }));
    return;
  }
  if (pathname === '/mock/error-500') {
    stats.errors += 1;
    send(res, 500, 'text/plain; charset=utf-8', 'upstream exploded');
    return;
  }
  if (pathname === '/mock/stats') {
    send(res, 200, 'application/json; charset=utf-8', JSON.stringify({ ...stats, flakyRequests }));
    return;
  }
  if (pathname.startsWith('/mock/filler/')) {
    stats.media += 1;
    stats.fillerHits += 1;
    send(res, 404, 'text/plain; charset=utf-8', 'mock filler stream is not meant to be played');
    return;
  }
  if (pathname.startsWith('/mock/')) {
    const name = pathname.slice('/mock/'.length);
    if (!/^[a-zA-Z0-9._-]+$/.test(name)) { send(res, 400, 'text/plain', 'bad name'); return; }
    const filePath = path.join(fixtures, name);
    try {
      const body = fs.readFileSync(filePath);
      stats.media += 1;
      send(res, 200, mime[path.extname(name).toLowerCase()] || 'application/octet-stream', body);
    } catch {
      send(res, 404, 'text/plain', 'fixture not found; generate it with ffmpeg (see README)');
    }
    return;
  }
  send(res, 404, 'text/plain', 'not found');
});

server.listen(port, '127.0.0.1', () => {
  console.log(`IPTV mock server: ${baseUrl({ headers: {} })}/mock/playlist.m3u  fixtures=${fixtures}  filler=${fillerCount}  flakyHits=${flakyHits}`);
});
