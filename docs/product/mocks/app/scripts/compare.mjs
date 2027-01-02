import { readPng, comparePng } from './png.mjs';

// Pixel comparison of two frame PNGs: differing pixel count, the largest
// per-channel delta, and where the differences are. Exits non-zero on any
// difference, so the export script can gate on it.
//
//   node scripts/compare.mjs <new.png> <reference.png>
const [a, b] = process.argv.slice(2);
if (!a || !b) {
  console.error('usage: node scripts/compare.mjs <new.png> <reference.png>');
  process.exit(2);
}

const left = readPng(a);
const right = readPng(b);
const result = comparePng(left, right);

console.log(`new        ${a}  ${left.width}x${left.height}  ${left.channels === 4 ? 'RGBA' : 'RGB'}`);
console.log(`reference  ${b}  ${right.width}x${right.height}  ${right.channels === 4 ? 'RGBA' : 'RGB'}`);

if (result.sizeMismatch) {
  const [w1, h1, w2, h2] = result.sizeMismatch;
  console.log(`size differs: ${w1}x${h1} vs ${w2}x${h2}`);
  process.exit(1);
}

console.log(`differing pixels  ${result.differing} of ${result.pixels}`);
console.log(`max channel delta ${result.maxDelta}`);

if (result.differing) {
  console.log(`difference box    x ${result.box.x[0]}..${result.box.x[1]}  y ${result.box.y[0]}..${result.box.y[1]}`);
  console.log('first differences:');
  for (const { x, y, delta } of result.first) console.log(`  (${x}, ${y}) delta ${delta}`);
  process.exit(1);
}

console.log('identical');
