'use strict';

/*
 * IPTV persistence layer.
 *
 * Uses Electron's built-in Node `node:sqlite` (SQLite compiled into Electron 45's
 * Node 24 runtime) so the packaged app never has to rebuild a native addon
 * against Electron's ABI. The schema follows docs/iptv-electron-integration.md
 * with two small additions:
 *   - EPG rows are scoped by playlist_id so two subscriptions can carry
 *     different guides without overwriting each other.
 *   - refresh bookkeeping columns (last_attempt_at / epg_last_attempt_at) so the
 *     background refresher can back off after 503s instead of hammering.
 */

const fs = require('node:fs');
const path = require('node:path');
const { DatabaseSync } = require('node:sqlite');

const DEFAULT_GROUP = '未分组';

function toInt(value, fallback = 0) {
  const number = Number(value);
  return Number.isFinite(number) ? Math.trunc(number) : fallback;
}

function normalizeText(value) {
  return String(value == null ? '' : value).normalize('NFKC').toLowerCase().replace(/[^\p{L}\p{N}]+/gu, '');
}

const QUALITY_SUFFIX = /(?:hd|fhd|uhd|sd|4k|8k|高清|超清|蓝光|标清|流畅)+$/u;

function baseName(normalized) {
  const stripped = normalized.replace(QUALITY_SUFFIX, '');
  return stripped || normalized;
}

class IptvStore {
  constructor(dbPath) {
    this.dbPath = dbPath;
    if (dbPath !== ':memory:') fs.mkdirSync(path.dirname(dbPath), { recursive: true });
    this.db = new DatabaseSync(dbPath);
    this.db.exec('PRAGMA journal_mode = WAL;');
    this.db.exec('PRAGMA synchronous = NORMAL;');
    this.db.exec('PRAGMA foreign_keys = ON;');
    this.db.exec('PRAGMA busy_timeout = 4000;');
    this.migrate();
  }

  migrate() {
    this.db.exec(`
      CREATE TABLE IF NOT EXISTS playlists (
        id TEXT PRIMARY KEY,
        name TEXT NOT NULL,
        url TEXT NOT NULL,
        epg_url TEXT,
        created_at INTEGER NOT NULL,
        updated_at INTEGER,
        last_error TEXT,
        last_error_code TEXT,
        last_attempt_at INTEGER,
        epg_updated_at INTEGER,
        epg_last_error TEXT,
        epg_last_attempt_at INTEGER,
        channel_count INTEGER NOT NULL DEFAULT 0,
        epg_program_count INTEGER NOT NULL DEFAULT 0
      );
      CREATE TABLE IF NOT EXISTS channels (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        playlist_id TEXT NOT NULL,
        name TEXT NOT NULL,
        group_name TEXT NOT NULL DEFAULT '${DEFAULT_GROUP}',
        tvg_id TEXT,
        tvg_name TEXT,
        tvg_logo TEXT,
        url TEXT NOT NULL,
        sort_order INTEGER DEFAULT 0,
        hidden INTEGER DEFAULT 0,
        favorite INTEGER DEFAULT 0,
        UNIQUE(playlist_id, url)
      );
      CREATE INDEX IF NOT EXISTS idx_channels_playlist_order ON channels(playlist_id, sort_order, id);
      CREATE TABLE IF NOT EXISTS epg_channels (
        playlist_id TEXT NOT NULL,
        id TEXT NOT NULL,
        display_name TEXT,
        name_norm TEXT,
        name_base TEXT,
        id_norm TEXT,
        id_base TEXT,
        PRIMARY KEY (playlist_id, id)
      );
      CREATE INDEX IF NOT EXISTS idx_epg_channels_names ON epg_channels(playlist_id, name_norm);
      CREATE INDEX IF NOT EXISTS idx_epg_channels_base ON epg_channels(playlist_id, name_base);
      CREATE TABLE IF NOT EXISTS epg_programs (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        playlist_id TEXT NOT NULL,
        channel_id TEXT NOT NULL,
        start_ts INTEGER NOT NULL,
        stop_ts INTEGER NOT NULL,
        title TEXT NOT NULL,
        description TEXT
      );
      CREATE INDEX IF NOT EXISTS idx_epg_channel_time ON epg_programs(playlist_id, channel_id, start_ts, stop_ts);
      CREATE TABLE IF NOT EXISTS settings (
        key TEXT PRIMARY KEY,
        value TEXT
      );
    `);
  }

  close() {
    try { this.db.close(); } catch {}
  }

  transaction(fn) {
    this.db.exec('BEGIN IMMEDIATE');
    try {
      const result = fn();
      this.db.exec('COMMIT');
      return result;
    } catch (error) {
      try { this.db.exec('ROLLBACK'); } catch {}
      throw error;
    }
  }

  /* ---------- playlists ---------- */

  listPlaylists() {
    return this.db.prepare(`
      SELECT p.*,
        (SELECT COUNT(*) FROM channels c WHERE c.playlist_id = p.id AND c.hidden = 0) AS channel_count_live,
        (SELECT COUNT(*) FROM channels c WHERE c.playlist_id = p.id AND c.favorite = 1 AND c.hidden = 0) AS favorite_count
      FROM playlists p
      ORDER BY p.created_at ASC, p.id ASC
    `).all();
  }

  getPlaylist(id) {
    return this.db.prepare(`
      SELECT p.*,
        (SELECT COUNT(*) FROM channels c WHERE c.playlist_id = p.id AND c.hidden = 0) AS channel_count_live,
        (SELECT COUNT(*) FROM channels c WHERE c.playlist_id = p.id AND c.favorite = 1 AND c.hidden = 0) AS favorite_count
      FROM playlists p WHERE p.id = ?
    `).get(String(id)) || null;
  }

  findPlaylistByUrl(url) {
    return this.db.prepare('SELECT * FROM playlists WHERE url = ?').get(String(url)) || null;
  }

  insertPlaylist(record) {
    this.db.prepare(`
      INSERT INTO playlists (id, name, url, epg_url, created_at, updated_at, last_error, last_error_code, last_attempt_at,
        epg_updated_at, epg_last_error, epg_last_attempt_at, channel_count, epg_program_count)
      VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
    `).run(
      record.id,
      record.name,
      record.url,
      record.epgUrl || null,
      toInt(record.createdAt),
      record.updatedAt == null ? null : toInt(record.updatedAt),
      record.lastError || null,
      record.lastErrorCode || null,
      record.lastAttemptAt == null ? null : toInt(record.lastAttemptAt),
      record.epgUpdatedAt == null ? null : toInt(record.epgUpdatedAt),
      record.epgLastError || null,
      record.epgLastAttemptAt == null ? null : toInt(record.epgLastAttemptAt),
      toInt(record.channelCount),
      toInt(record.epgProgramCount),
    );
  }

  updatePlaylist(id, fields) {
    const allowed = [
      'name', 'url', 'epg_url', 'updated_at', 'last_error', 'last_error_code', 'last_attempt_at',
      'epg_updated_at', 'epg_last_error', 'epg_last_attempt_at', 'channel_count', 'epg_program_count',
    ];
    const keys = Object.keys(fields).filter((key) => allowed.includes(key));
    if (!keys.length) return;
    const assignments = keys.map((key) => `${key} = ?`).join(', ');
    const values = keys.map((key) => {
      const value = fields[key];
      if (value === undefined) return null;
      if (typeof value === 'boolean') return value ? 1 : 0;
      return value;
    });
    this.db.prepare(`UPDATE playlists SET ${assignments} WHERE id = ?`).run(...values, String(id));
  }

  deletePlaylist(id) {
    const playlistId = String(id);
    this.transaction(() => {
      this.db.prepare('DELETE FROM epg_programs WHERE playlist_id = ?').run(playlistId);
      this.db.prepare('DELETE FROM epg_channels WHERE playlist_id = ?').run(playlistId);
      this.db.prepare('DELETE FROM channels WHERE playlist_id = ?').run(playlistId);
      this.db.prepare('DELETE FROM playlists WHERE id = ?').run(playlistId);
    });
  }

  /* ---------- channels ---------- */

  /**
   * Upsert channels for a playlist inside one transaction. Existing rows keep
   * favorite / hidden / sort_order; only descriptive metadata is refreshed.
   * Channels that disappeared from the new playlist are removed.
   */
  replaceChannels(playlistId, channels) {
    const pid = String(playlistId);
    const upsert = this.db.prepare(`
      INSERT INTO channels (playlist_id, name, group_name, tvg_id, tvg_name, tvg_logo, url, sort_order, hidden, favorite)
      VALUES (?, ?, ?, ?, ?, ?, ?, ?, 0, 0)
      ON CONFLICT(playlist_id, url) DO UPDATE SET
        name = excluded.name,
        group_name = excluded.group_name,
        tvg_id = excluded.tvg_id,
        tvg_name = excluded.tvg_name,
        tvg_logo = excluded.tvg_logo
    `);
    return this.transaction(() => {
      const existing = this.db.prepare('SELECT id, url FROM channels WHERE playlist_id = ?').all(pid);
      const existingUrls = new Set(existing.map((row) => row.url));
      const incomingUrls = new Set();
      let added = 0;
      let order = 0;
      for (const channel of channels) {
        const url = String(channel.url || '').trim();
        if (!url || incomingUrls.has(url)) continue;
        incomingUrls.add(url);
        if (!existingUrls.has(url)) added += 1;
        upsert.run(
          pid,
          String(channel.name || '').trim() || url,
          String(channel.group || '').trim() || DEFAULT_GROUP,
          channel.tvgId ? String(channel.tvgId) : null,
          channel.tvgName ? String(channel.tvgName) : null,
          channel.tvgLogo ? String(channel.tvgLogo) : null,
          url,
          order,
        );
        order += 1;
      }
      const remove = this.db.prepare('DELETE FROM channels WHERE id = ?');
      let removed = 0;
      for (const row of existing) {
        if (!incomingUrls.has(row.url)) {
          remove.run(row.id);
          removed += 1;
        }
      }
      this.db.prepare('UPDATE playlists SET channel_count = ? WHERE id = ?').run(incomingUrls.size, pid);
      return { total: incomingUrls.size, added, removed };
    });
  }

  listChannels(playlistId, { includeHidden = false } = {}) {
    const hiddenClause = includeHidden ? '' : 'AND hidden = 0';
    return this.db.prepare(`
      SELECT id, playlist_id, name, group_name, tvg_id, tvg_name, tvg_logo, url, sort_order, hidden, favorite
      FROM channels
      WHERE playlist_id = ? ${hiddenClause}
      ORDER BY favorite DESC, sort_order ASC, id ASC
    `).all(String(playlistId));
  }

  getChannel(channelId) {
    return this.db.prepare('SELECT * FROM channels WHERE id = ?').get(toInt(channelId)) || null;
  }

  countChannels(playlistId, includeHidden = false) {
    const sql = includeHidden
      ? 'SELECT COUNT(*) AS n FROM channels WHERE playlist_id = ?'
      : 'SELECT COUNT(*) AS n FROM channels WHERE playlist_id = ? AND hidden = 0';
    return Number(this.db.prepare(sql).get(String(playlistId))?.n || 0);
  }

  countFavorites(playlistId) {
    return Number(this.db.prepare('SELECT COUNT(*) AS n FROM channels WHERE playlist_id = ? AND favorite = 1 AND hidden = 0').get(String(playlistId))?.n || 0);
  }

  listGroups(playlistId) {
    return this.db.prepare(`
      SELECT group_name AS name, COUNT(*) AS count, MIN(sort_order) AS first_order
      FROM channels
      WHERE playlist_id = ? AND hidden = 0
      GROUP BY group_name
      ORDER BY first_order ASC, group_name ASC
    `).all(String(playlistId));
  }

  setFavorite(channelId, favorite) {
    const result = this.db.prepare('UPDATE channels SET favorite = ? WHERE id = ?').run(favorite ? 1 : 0, toInt(channelId));
    return result.changes > 0 ? this.getChannel(channelId) : null;
  }

  setHidden(channelId, hidden) {
    const result = this.db.prepare('UPDATE channels SET hidden = ? WHERE id = ?').run(hidden ? 1 : 0, toInt(channelId));
    return result.changes > 0 ? this.getChannel(channelId) : null;
  }

  /* ---------- EPG ---------- */

  replaceEpg(playlistId, { channels = [], programs = [] } = {}) {
    const pid = String(playlistId);
    const insertChannel = this.db.prepare(`
      INSERT OR IGNORE INTO epg_channels (playlist_id, id, display_name, name_norm, name_base, id_norm, id_base)
      VALUES (?, ?, ?, ?, ?, ?, ?)
    `);
    const insertProgram = this.db.prepare(`
      INSERT INTO epg_programs (playlist_id, channel_id, start_ts, stop_ts, title, description)
      VALUES (?, ?, ?, ?, ?, ?)
    `);
    return this.transaction(() => {
      this.db.prepare('DELETE FROM epg_programs WHERE playlist_id = ?').run(pid);
      this.db.prepare('DELETE FROM epg_channels WHERE playlist_id = ?').run(pid);
      for (const channel of channels) {
        const id = String(channel.id || '').trim();
        if (!id) continue;
        const displayName = String(channel.displayName || id).trim() || id;
        const norm = normalizeText(displayName);
        const idNorm = normalizeText(id);
        insertChannel.run(
          pid, id, displayName,
          norm || null, norm ? baseName(norm) : null,
          idNorm || null, idNorm ? baseName(idNorm) : null,
        );
      }
      let inserted = 0;
      for (const program of programs) {
        const channelId = String(program.channelId || '').trim();
        const start = Number(program.start);
        const stop = Number(program.stop);
        const title = String(program.title || '').trim();
        if (!channelId || !title || !Number.isFinite(start) || !Number.isFinite(stop) || stop <= start) continue;
        insertProgram.run(pid, channelId, Math.trunc(start), Math.trunc(stop), title, program.description ? String(program.description) : null);
        inserted += 1;
      }
      this.db.prepare('UPDATE playlists SET epg_program_count = ? WHERE id = ?').run(inserted, pid);
      return { channels: channels.length, programs: inserted };
    });
  }

  listEpgChannels(playlistId) {
    return this.db.prepare('SELECT id, display_name FROM epg_channels WHERE playlist_id = ?').all(String(playlistId));
  }

  /**
   * Map a channel row to an XMLTV channel id.
   * Priority: tvg-id -> tvg-name -> channel name, then normalised name/base-name
   * variants against the guide's channel ids and display names.
   */
  resolveEpgIds(playlistId, channel) {
    const pid = String(playlistId);
    const result = [];
    const push = (id) => { if (id && !result.includes(id)) result.push(id); };
    const hasPrograms = this.db.prepare('SELECT 1 AS ok FROM epg_programs WHERE playlist_id = ? AND channel_id = ? LIMIT 1');

    for (const candidate of [channel.tvg_id, channel.tvg_name]) {
      const id = String(candidate || '').trim();
      if (id && hasPrograms.get(pid, id)) push(id);
    }

    const names = [channel.name, channel.tvg_name, channel.tvg_id].map((value) => String(value || '').trim()).filter(Boolean);
    const normVariants = new Set();
    for (const name of names) {
      const norm = normalizeText(name);
      if (!norm) continue;
      normVariants.add(norm);
      normVariants.add(baseName(norm));
    }
    const findByNorm = this.db.prepare(`
      SELECT id FROM epg_channels
      WHERE playlist_id = ? AND (name_norm = ? OR name_base = ? OR id_norm = ? OR id_base = ?)
      ORDER BY id ASC LIMIT 1
    `);
    for (const variant of normVariants) {
      const row = findByNorm.get(pid, variant, variant, variant, variant);
      if (row?.id && hasPrograms.get(pid, row.id)) push(row.id);
    }
    return result;
  }

  nowNextForChannel(playlistId, channel, now = Date.now()) {
    const empty = { current: null, next: null, epgId: null };
    if (!channel) return empty;
    const ids = this.resolveEpgIds(playlistId, channel);
    if (!ids.length) return empty;
    const currentStmt = this.db.prepare(`
      SELECT channel_id, title, description, start_ts, stop_ts FROM epg_programs
      WHERE playlist_id = ? AND channel_id = ? AND start_ts <= ? AND stop_ts > ?
      ORDER BY start_ts DESC LIMIT 1
    `);
    const nextStmt = this.db.prepare(`
      SELECT channel_id, title, description, start_ts, stop_ts FROM epg_programs
      WHERE playlist_id = ? AND channel_id = ? AND start_ts > ?
      ORDER BY start_ts ASC LIMIT 1
    `);
    for (const epgId of ids) {
      const current = currentStmt.get(String(playlistId), epgId, now, now) || null;
      const next = nextStmt.get(String(playlistId), epgId, now) || null;
      if (current || next) {
        return {
          epgId,
          current: current ? { title: current.title, description: current.description || '', start: current.start_ts, stop: current.stop_ts } : null,
          next: next ? { title: next.title, description: next.description || '', start: next.start_ts, stop: next.stop_ts } : null,
        };
      }
    }
    return empty;
  }

  /* ---------- settings ---------- */

  getAllSettings() {
    const rows = this.db.prepare('SELECT key, value FROM settings').all();
    const result = {};
    for (const row of rows) {
      try { result[row.key] = JSON.parse(row.value); } catch { result[row.key] = row.value; }
    }
    return result;
  }

  setSetting(key, value) {
    this.db.prepare(`
      INSERT INTO settings (key, value) VALUES (?, ?)
      ON CONFLICT(key) DO UPDATE SET value = excluded.value
    `).run(String(key), JSON.stringify(value === undefined ? null : value));
  }
}

module.exports = { IptvStore, normalizeText, baseName, DEFAULT_GROUP };
