'use strict';

/*
 * XMLTV (EPG) parsing for Relay TV's IPTV module.
 *
 * The guide can be tens of megabytes, so it is parsed with a streaming SAX
 * parser (`saxes`) instead of DOMParser. XMLTV timestamps look like
 * "20261231193000 +0800"; they are converted to UTC milliseconds by arithmetic
 * (Date.UTC minus the offset) and never through `new Date(string)`, which would
 * interpret the wall-clock time in the machine's local zone.
 */

const { SaxesParser } = require('saxes');

const MINUTE = 60 * 1000;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;

/**
 * Parse an XMLTV timestamp into UTC epoch milliseconds.
 * Supports "YYYYMMDDHHMMSS +HHMM", "YYYYMMDDHHMMSS+HH:MM", and the XMLTV
 * default of no offset (UTC). Returns null for malformed values.
 */
function parseXmltvTime(value) {
  if (typeof value !== 'string') return null;
  const match = /^\s*(\d{4})(\d{2})(\d{2})(\d{2})(\d{2})(\d{2})?(?:\s*([+-])(\d{2}):?(\d{2})?)?\s*$/.exec(value);
  if (!match) return null;
  const year = Number(match[1]);
  const month = Number(match[2]);
  const day = Number(match[3]);
  const hour = Number(match[4]);
  const minute = Number(match[5]);
  const second = match[6] === undefined ? 0 : Number(match[6]);
  if (month < 1 || month > 12 || day < 1 || day > 31 || hour > 23 || minute > 59 || second > 60) return null;

  let offsetMinutes = 0;
  if (match[7]) {
    const offsetHours = Number(match[8]);
    const offsetMins = match[9] === undefined ? 0 : Number(match[9]);
    if (offsetHours > 14 || offsetMins > 59) return null;
    offsetMinutes = (match[7] === '+' ? 1 : -1) * (offsetHours * 60 + offsetMins);
  }
  return Date.UTC(year, month - 1, day, hour, minute, Math.min(second, 59)) - offsetMinutes * MINUTE;
}

function cleanText(value, maxLength) {
  const text = String(value || '').replace(/\s+/g, ' ').trim();
  return text.length > maxLength ? text.slice(0, maxLength) : text;
}

/**
 * @param {string} xmlText Raw XMLTV document.
 * @param {{ now?: number, lookbackMs?: number, futureMs?: number }} [options]
 * @returns {{ channels: Array<{id:string, displayName:string}>, programs: Array<{channelId:string,start:number,stop:number,title:string,description:string}>, skipped: number }}
 */
function parseXmltv(xmlText, options = {}) {
  if (typeof xmlText !== 'string') throw new Error('XMLTV input must be text');
  const text = xmlText.replace(/^\uFEFF/, '');
  const now = Number.isFinite(options.now) ? options.now : Date.now();
  const lookbackMs = Number.isFinite(options.lookbackMs) ? options.lookbackMs : 12 * HOUR;
  const futureMs = Number.isFinite(options.futureMs) ? options.futureMs : 14 * DAY;
  const earliestStop = now - lookbackMs;
  const latestStart = now + futureMs;

  const channels = [];
  const channelIds = new Set();
  const declaredChannelIds = new Set();
  const programs = [];
  let skipped = 0;
  let rootSeen = false;

  let current = null;
  let capture = null;
  let buffer = '';
  let parseError = null;

  const parser = new SaxesParser({ xmlns: false });
  parser.on('error', (error) => { if (!parseError) parseError = error; });

  parser.on('opentag', (node) => {
    const name = String(node.name || '').toLowerCase();
    if (!rootSeen) {
      rootSeen = true;
      if (name !== 'tv') {
        const error = new Error(`Unexpected XMLTV root element <${node.name}>`);
        error.code = 'INVALID_EPG';
        parseError = error;
        return;
      }
    }
    if (parseError) return;
    if (name === 'channel') {
      const id = String(node.attributes.id || '').trim();
      current = { type: 'channel', id, displayName: '' };
    } else if (name === 'programme') {
      current = {
        type: 'programme',
        channelId: String(node.attributes.channel || '').trim(),
        start: node.attributes.start,
        stop: node.attributes.stop,
        title: '',
        description: '',
      };
    } else if (current?.type === 'channel' && name === 'display-name' && !current.displayName) {
      capture = 'display-name';
      buffer = '';
    } else if (current?.type === 'programme' && (name === 'title' || name === 'desc')) {
      // Keep the first title/desc; some guides repeat them per language.
      const target = name === 'title' ? 'title' : 'description';
      if (!current[target]) {
        capture = target;
        buffer = '';
      }
    }
  });

  const appendText = (value) => { if (capture) buffer += value; };
  parser.on('text', appendText);
  parser.on('cdata', appendText);

  parser.on('closetag', (node) => {
    if (parseError) return;
    const name = String(node.name || '').toLowerCase();
    if (capture && ((capture === 'display-name' && name === 'display-name') || (capture === 'title' && name === 'title') || (capture === 'description' && name === 'desc'))) {
      if (current?.type === 'channel' && capture === 'display-name') current.displayName = cleanText(buffer, 200);
      if (current?.type === 'programme' && capture === 'title') current.title = cleanText(buffer, 300);
      if (current?.type === 'programme' && capture === 'description') current.description = cleanText(buffer, 2000);
      capture = null;
      buffer = '';
      return;
    }
    if (name === 'channel' && current?.type === 'channel') {
      if (current.id) {
        channelIds.add(current.id);
        declaredChannelIds.add(current.id);
        channels.push({ id: current.id, displayName: current.displayName || current.id });
      }
      current = null;
    } else if (name === 'programme' && current?.type === 'programme') {
      const start = parseXmltvTime(current.start);
      const stop = parseXmltvTime(current.stop);
      if (current.channelId && current.title && start !== null && stop !== null && stop > start && stop > earliestStop && start < latestStart) {
        channelIds.add(current.channelId);
        programs.push({
          channelId: current.channelId,
          start,
          stop,
          title: current.title,
          description: current.description || '',
        });
      } else {
        skipped += 1;
      }
      current = null;
    }
  });

  try {
    parser.write(text).close();
  } catch (error) {
    if (!parseError) parseError = error;
  }
  if (parseError) {
    const wrapped = new Error(`EPG XML could not be parsed: ${parseError.message || parseError}`);
    wrapped.code = 'INVALID_EPG';
    throw wrapped;
  }
  if (!rootSeen) {
    const error = new Error('EPG XML is empty');
    error.code = 'INVALID_EPG';
    throw error;
  }

  // Programmes may reference channels that have no <channel> element; add them
  // so name-based lookups still see every guide channel.
  for (const id of channelIds) {
    if (!declaredChannelIds.has(id)) channels.push({ id, displayName: id });
  }

  return { channels, programs, skipped };
}

module.exports = { parseXmltv, parseXmltvTime };
