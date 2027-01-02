import { spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { createHash } from 'node:crypto';
import { readPng, comparePng } from './png.mjs';

// One command, on a clean checkout:
//
//   npm run export                # renders 01-home
//   npm run export -- --frame 04-game-states
//
// It installs the app's dependencies if they are missing, builds the app, has
// Chrome render the fixture to app/out/<frame>.png, and compares that render
// pixel by pixel with the frame PNG in docs/product/mocks. The reference PNG is
// only written when nothing differs, so a redesign can never slip in through a
// re-export.
const app = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const mocks = resolve(app, '..');
const frameId = process.argv.includes('--frame') ? process.argv[process.argv.indexOf('--frame') + 1] : '01-home';

if (!existsSync(join(app, 'src', 'fixtures', `${frameId}.js`))) {
  const known = readdirSync(join(app, 'src', 'fixtures')).filter((name) => name.endsWith('.js')).map((name) => name.slice(0, -3));
  fail(`no fixture src/fixtures/${frameId}.js. Ported frames: ${known.join(', ')}`);
}

const CHROME_CANDIDATES = [
  process.env.CHROME,
  process.env.CHROME_PATH,
  'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe',
  '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
  '/usr/bin/google-chrome',
  '/usr/bin/chromium',
  '/usr/bin/chromium-browser',
].filter(Boolean);

step('install');
if (!existsSync(join(app, 'node_modules', 'vite'))) {
  run('npm', [existsSync(join(app, 'package-lock.json')) ? 'ci' : 'install', '--no-audit', '--no-fund'], app);
}

step('build');
run('npm', ['run', 'build'], app);

step('render');
const chrome = CHROME_CANDIDATES.find((path) => existsSync(path));
if (!chrome) fail(`no Chrome found. Set CHROME to your chrome executable. Looked at:\n  ${CHROME_CANDIDATES.join('\n  ')}`);

const outDir = join(app, 'out');
mkdirSync(outDir, { recursive: true });
const shot = join(outDir, `${frameId}.png`);
const page = pathToFileURL(join(app, 'dist', 'index.html')).href;
const url = `${page}?frame=${encodeURIComponent(frameId)}`;

// The documented render command, unchanged: same flags, same 1920x1080 window,
// same virtual time budget.
const args = [
  '--headless=new',
  '--disable-gpu',
  '--hide-scrollbars',
  '--force-device-scale-factor=1',
  '--window-size=1920,1080',
  '--allow-file-access-from-files',
  '--virtual-time-budget=4000',
  `--screenshot=${shot}`,
  url,
];
console.log(`${chrome} ${args.map((arg) => (arg.includes(' ') ? `"${arg}"` : arg)).join(' ')}`);
run(chrome, args, app);
if (!existsSync(shot)) fail(`Chrome wrote no screenshot to ${shot}`);

step('compare');
const reference = join(mocks, `${frameId}.png`);
if (!existsSync(reference)) {
  copyFileSync(shot, reference);
  console.log(`no reference PNG yet - wrote ${relative(process.cwd(), reference)}`);
  process.exit(0);
}

const rendered = readPng(shot);
const expected = readPng(reference);
const result = comparePng(rendered, expected);
console.log(`render     ${rendered.width}x${rendered.height}`);
console.log(`reference  ${expected.width}x${expected.height}  ${relative(mocks, reference)}`);

if (result.sizeMismatch) {
  const [w1, h1, w2, h2] = result.sizeMismatch;
  fail(`size differs: ${w1}x${h1} vs ${w2}x${h2}`);
}

console.log(`differing pixels  ${result.differing} of ${result.pixels}`);
console.log(`max channel delta ${result.maxDelta}`);

if (result.differing) {
  console.log(`difference box    x ${result.box.x[0]}..${result.box.x[1]}  y ${result.box.y[0]}..${result.box.y[1]}`);
  for (const { x, y, delta } of result.first) console.log(`  (${x}, ${y}) delta ${delta}`);
  fail(`${frameId} does not match ${relative(mocks, reference)} - the reference PNG was left alone`);
}

const before = createHash('sha1').update(readFileSync(reference)).digest('hex');
const after = createHash('sha1').update(readFileSync(shot)).digest('hex');
copyFileSync(shot, reference);
console.log(`wrote ${relative(mocks, reference)} (${before === after ? 'byte-identical to the frame PNG' : 'same pixels, different bytes'})`);

function step(name) {
  console.log(`\n== ${name}`);
}

function run(command, args, cwd) {
  // Through the shell, so `npm` resolves on Windows; paths with spaces are
  // quoted here rather than by the shell.
  const line = [command, ...args].map((part) => (/\s/.test(part) ? `"${part}"` : part)).join(' ');
  const result = spawnSync(line, { cwd, stdio: 'inherit', shell: true });
  if (result.status !== 0) fail(`${command} exited with ${result.status}`);
}

function fail(message) {
  console.error(`\nFAILED: ${message}`);
  process.exit(1);
}
