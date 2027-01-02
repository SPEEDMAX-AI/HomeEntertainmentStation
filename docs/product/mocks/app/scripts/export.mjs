import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readdirSync, readFileSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { readPng, comparePng } from './png.mjs';

// One command, on a clean checkout (API §6, §8 A6):
//
//   node scripts/export.mjs                      # every fixture
//   node scripts/export.mjs --frame 01-home
//   node scripts/export.mjs --frame 01-home 02-same-title
//   node scripts/export.mjs 01-home              # same thing without the flag
//
// It installs the app's dependencies if they are missing, builds the app, has
// Chrome render each fixture to app/out/<frame>.png with the frames' own render
// command, and compares every render pixel by pixel with
// docs/product/mocks/<frame>.png. One line per frame; exit 1 if any differs.
//
// The reference PNGs are read-only: this script never writes into
// docs/product/mocks, so a render can never quietly become the new reference.
const app = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const mocks = resolve(app, '..', 'baseline');
const fixtureDir = join(app, 'src', 'fixtures');

const ported = readdirSync(fixtureDir).filter((name) => name.endsWith('.js')).map((name) => name.slice(0, -3));
const frames = framesFromArgs(process.argv.slice(2));
const missing = frames.filter((id) => !ported.includes(id));
if (missing.length) fail(`no fixture src/fixtures/<frame>.js for: ${missing.join(', ')}\nPorted frames: ${ported.join(', ')}`);
if (!frames.length) frames.push(...ported);

// A fixture that names a view nothing in views/ registers renders an empty
// frame - a whole-canvas diff that reads like a component regression. Such a
// frame fails without a render and says so in its own line (API §9: a view
// registers by file name, and a <Name>View.jsx file also answers to <name>).
const missingViews = new Map();
for (const frame of frames) {
  const view = viewOf(frame);
  if (view && !viewNames().includes(view)) missingViews.set(frame, view);
}

function viewOf(frame) {
  const source = readFileSync(join(fixtureDir, `${frame}.js`), 'utf8');
  return (source.match(/^\s*view:\s*['"]([^'"]+)['"]/m) ?? [])[1];
}

function viewNames() {
  const files = readdirSync(join(app, 'src', 'views')).filter((name) => name.endsWith('.jsx'));
  return files
    .map((name) => name.slice(0, -4))
    .flatMap((file) => (file.endsWith('View') && file.length > 4 ? [file, file.slice(0, -4).charAt(0).toLowerCase() + file.slice(1, -4)] : [file]));
}

// `--frame a b c`, `--frame a --frame b` and a bare list name the same frames:
// every argument that is not an option is a frame id.
function framesFromArgs(args) {
  const ids = [];
  for (const arg of args) {
    if (arg === '--frame') continue;
    if (arg.startsWith('--frame=')) ids.push(arg.slice('--frame='.length));
    else if (arg.startsWith('-')) fail(`unknown option ${arg}\nusage: node scripts/export.mjs [--frame <id> ...]`);
    else ids.push(arg);
  }
  return ids;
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
const page = pathToFileURL(join(app, 'dist', 'index.html')).href;

const results = [];
for (const frame of frames) {
  const shot = join(outDir, `${frame}.png`);

  // A frame that differs is rendered again before it is called a regression.
  // The documented Chrome command occasionally shoots a poster art box a couple
  // of units off (<= 4/255 on a hundred-odd pixels, roughly one render in five
  // on one worker's machine; it moves between frames and boxes). A design
  // change is deterministic and differs on every attempt, so:
  //   - a diff whose largest channel delta is above FLAKE_DELTA is real and
  //     fails at once - no retry, no wasted renders;
  //   - a diff at or below it is retried, up to ATTEMPTS renders, and a clean
  //     render is reported as what it is rather than swallowed.
  // Nothing is ever accepted as identical: the gate passes only on a render that
  // matches the reference PNG exactly, pixel for pixel.
  const ATTEMPTS = 5;
  const FLAKE_DELTA = 4;

  // A frame whose fixture names a view nothing registers cannot be rendered into
  // anything but an empty canvas: fail it here, with the reason in its own line.
  if (missingViews.has(frame)) {
    results.push({
      frame,
      differs: true,
      attempts: 0,
      line: `${frame}  names view '${missingViews.get(frame)}', which no file in src/views registers (views: ${viewNames().join(', ')})`,
    });
    continue;
  }

  let result;
  let attempts = 0;
  for (attempts = 1; attempts <= ATTEMPTS; attempts += 1) {
    render(chrome, frame, shot, page);
    result = compare(frame, shot);
    if (!result.differs || result.maxDelta > FLAKE_DELTA) break;
  }
  results.push({ ...result, attempts });
}

step('diff');
for (const result of results) {
  console.log(result.line);
  if (!result.differs && result.attempts > 1) {
    console.log(`  ${result.frame}: clean on render ${result.attempts} - render 1 differed, an intermittent rasteriser diff rather than a regression`);
  }
}

const failed = results.filter((result) => result.differs);
console.log(`\n${results.length - failed.length} of ${results.length} frames identical to their reference PNG`);
if (failed.length) fail(`${failed.map((result) => result.frame).join(', ')} differ from the reference PNG`);

function render(chrome, frame, shot, page) {
  const url = `${page}?frame=${encodeURIComponent(frame)}`;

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
  console.log(`\n${chrome} ${args.map((arg) => (arg.includes(' ') ? `"${arg}"` : arg)).join(' ')}`);
  run(chrome, args, app, true);
}

function compare(frame, shot) {
  const reference = join(mocks, `${frame}.png`);
  if (!existsSync(shot)) return { frame, differs: true, line: `${frame}  Chrome wrote no screenshot` };
  if (!existsSync(reference)) return { frame, differs: true, line: `${frame}  no reference PNG at ${relative(app, reference)}` };

  const rendered = readPng(shot);
  const expected = readPng(reference);
  const result = comparePng(rendered, expected);

  if (result.sizeMismatch) {
    const [w1, h1, w2, h2] = result.sizeMismatch;
    return { frame, differs: true, line: `${frame}  size differs: ${w1}x${h1} vs ${w2}x${h2}` };
  }

  const line = `${frame}  differing pixels ${result.differing} of ${result.pixels}, max channel delta ${result.maxDelta}`;
  if (!result.differing) return { frame, differs: false, line };

  const box = `  box x ${result.box.x[0]}..${result.box.x[1]} y ${result.box.y[0]}..${result.box.y[1]}`;
  const first = result.first.map(({ x, y, delta }) => `(${x}, ${y}) delta ${delta}`).join('  ');
  return { frame, differs: true, line: `${line}\n${box}\n  first: ${first}` };
}

function step(name) {
  console.log(`\n== ${name}`);
}

function run(command, args, cwd, quiet = false) {
  // Through the shell, so `npm` resolves on Windows; paths with spaces are
  // quoted here rather than by the shell.
  const line = [command, ...args].map((part) => (/\s/.test(part) ? `"${part}"` : part)).join(' ');
  const result = spawnSync(line, { cwd, stdio: quiet ? ['ignore', 'ignore', 'pipe'] : 'inherit', shell: true, encoding: 'utf8' });
  if (result.status !== 0) {
    if (quiet && result.stderr) console.error(result.stderr);
    fail(`${command} exited with ${result.status}`);
  }
}

function fail(message) {
  console.error(`\nFAILED: ${message}`);
  process.exit(1);
}
