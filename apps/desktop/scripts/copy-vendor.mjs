// Copies the browser build of hls.js into public/vendor so the renderer can
// load it as a plain <script> (CSP-friendly, no bundler, works in the packaged
// app and in the browser preview without exposing node_modules over HTTP).
import { copyFile, mkdir, readFile, writeFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const source = path.join(root, 'node_modules', 'hls.js', 'dist', 'hls.min.js');
const targetDir = path.join(root, 'public', 'vendor');
await mkdir(targetDir, { recursive: true });
await copyFile(source, path.join(targetDir, 'hls.min.js'));
const { version, license } = JSON.parse(await readFile(path.join(root, 'node_modules', 'hls.js', 'package.json'), 'utf8'));
await writeFile(
  path.join(targetDir, 'hls.version.txt'),
  `hls.js ${version} (${license})\nSource: node_modules/hls.js/dist/hls.min.js\n`,
);
console.log(`Copied hls.js ${version} -> public/vendor/hls.min.js`);
