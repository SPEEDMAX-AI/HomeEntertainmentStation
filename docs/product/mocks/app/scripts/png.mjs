import { inflateSync } from 'node:zlib';
import { readFileSync } from 'node:fs';

// A PNG reader for the one shape Chrome's screenshot writes: 8-bit, RGB or
// RGBA, not interlaced. No dependency, so the pixel comparison runs on a clean
// checkout with nothing installed.
const SIGNATURE = Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);

export function readPng(path) {
  const file = readFileSync(path);
  if (!file.subarray(0, 8).equals(SIGNATURE)) throw new Error(`${path} is not a PNG`);

  let width = 0;
  let height = 0;
  let colorType = 0;
  let bitDepth = 0;
  let interlace = 0;
  const chunks = [];

  for (let pos = 8; pos < file.length; ) {
    const length = file.readUInt32BE(pos);
    const type = file.toString('ascii', pos + 4, pos + 8);
    const data = file.subarray(pos + 8, pos + 8 + length);
    if (type === 'IHDR') {
      width = data.readUInt32BE(0);
      height = data.readUInt32BE(4);
      bitDepth = data[8];
      colorType = data[9];
      interlace = data[12];
    } else if (type === 'IDAT') {
      chunks.push(data);
    } else if (type === 'IEND') {
      break;
    }
    pos += 12 + length;
  }

  if (bitDepth !== 8 || interlace !== 0 || (colorType !== 2 && colorType !== 6)) {
    throw new Error(`${path}: unsupported PNG (bit depth ${bitDepth}, colour type ${colorType}, interlace ${interlace})`);
  }

  const channels = colorType === 6 ? 4 : 3;
  const stride = width * channels;
  const raw = inflateSync(Buffer.concat(chunks));
  const data = Buffer.alloc(height * stride);
  let previous = Buffer.alloc(stride);

  for (let y = 0; y < height; y += 1) {
    const offset = y * (stride + 1);
    const filter = raw[offset];
    const line = data.subarray(y * stride, (y + 1) * stride);
    raw.copy(line, 0, offset + 1, offset + 1 + stride);
    unfilter(filter, line, previous, channels);
    previous = line;
  }

  return { width, height, channels, data };
}

function unfilter(filter, line, previous, channels) {
  if (filter === 0) return;
  for (let i = 0; i < line.length; i += 1) {
    const left = i >= channels ? line[i - channels] : 0;
    const up = previous[i];
    if (filter === 1) line[i] = (line[i] + left) & 0xff;
    else if (filter === 2) line[i] = (line[i] + up) & 0xff;
    else if (filter === 3) line[i] = (line[i] + ((left + up) >> 1)) & 0xff;
    else if (filter === 4) line[i] = (line[i] + paeth(left, up, i >= channels ? previous[i - channels] : 0)) & 0xff;
    else throw new Error(`unknown PNG filter ${filter}`);
  }
}

function paeth(a, b, c) {
  const p = a + b - c;
  const pa = Math.abs(p - a);
  const pb = Math.abs(p - b);
  const pc = Math.abs(p - c);
  if (pa <= pb && pa <= pc) return a;
  return pb <= pc ? b : c;
}

// Pixel-by-pixel comparison: how many pixels differ at all, the largest
// per-channel delta, and where the differences are - enough to say which kind of
// mismatch it is (one asset, one text run, the whole canvas).
export function comparePng(a, b) {
  if (a.width !== b.width || a.height !== b.height) {
    return { sizeMismatch: [a.width, a.height, b.width, b.height] };
  }

  let differing = 0;
  let maxDelta = 0;
  const first = [];
  const xRange = [a.width, -1];
  const yRange = [a.height, -1];

  for (let y = 0; y < a.height; y += 1) {
    for (let x = 0; x < a.width; x += 1) {
      const pa = (y * a.width + x) * a.channels;
      const pb = (y * b.width + x) * b.channels;
      let delta = 0;
      for (let c = 0; c < 3; c += 1) {
        delta = Math.max(delta, Math.abs(a.data[pa + c] - b.data[pb + c]));
      }
      if (delta === 0) continue;
      differing += 1;
      maxDelta = Math.max(maxDelta, delta);
      xRange[0] = Math.min(xRange[0], x);
      xRange[1] = Math.max(xRange[1], x);
      yRange[0] = Math.min(yRange[0], y);
      yRange[1] = Math.max(yRange[1], y);
      if (first.length < 8) first.push({ x, y, delta });
    }
  }

  return {
    pixels: a.width * a.height,
    differing,
    maxDelta,
    first,
    box: differing ? { x: xRange, y: yRange } : null,
  };
}
