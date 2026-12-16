// Renders the gallery with easelkit-web (the WebAssembly build) into docs/images.
// The animated image is written as frames and joined by ffmpeg, which must be on PATH.
// Run after `npm run build:web`: node docs/examples/web/render.mjs
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = path.join(path.dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const dist = path.join(root, 'packages', 'easelkit-web', 'dist');
globalThis.EASELKIT_WASM = fs.readFileSync(path.join(dist, 'easelkit_wasm_bg.wasm'));
const { createCanvas, loadImage, GlobalFonts } = await import(pathToFileURL(path.join(dist, 'index.js')).href);
const { scenes, animations } = await import('./scenes.mjs');

for (const file of ['DejaVuSans.ttf', 'DejaVuSans-Bold.ttf']) {
  GlobalFonts.register(fs.readFileSync(path.join(root, 'test', 'fixtures', 'fonts', file)));
}
const images = path.join(root, 'docs', 'images');
const avatar = await loadImage(fs.readFileSync(path.join(images, 'avatar.png')));

for (const [name, draw] of Object.entries(scenes)) {
  const canvas = draw(createCanvas, avatar);
  const bytes = await canvas.encode('image/png');
  fs.writeFileSync(path.join(images, `web-${name}.png`), bytes);
  console.log(`web-${name}.png ${canvas.width}x${canvas.height} ${(bytes.length / 1024).toFixed(0)} KB`);
}

for (const [name, { draw, fps, seconds }] of Object.entries(animations)) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'easelkit-web-'));
  for (let i = 0; i < fps * seconds; i++) {
    const canvas = draw(createCanvas, avatar, i / fps);
    fs.writeFileSync(path.join(dir, `f${String(i).padStart(3, '0')}.png`), await canvas.encode('image/png'));
  }
  const out = path.join(images, `web-${name}.gif`);
  const filter = 'split[a][b];[a]palettegen=stats_mode=full[p];[b][p]paletteuse=diff_mode=rectangle:dither=sierra2_4a';
  const run = spawnSync('ffmpeg', ['-y', '-loglevel', 'error', '-framerate', String(fps), '-i', path.join(dir, 'f%03d.png'), '-vf', filter, '-loop', '0', out], { stdio: 'inherit' });
  fs.rmSync(dir, { recursive: true, force: true });
  if (run.error || run.status !== 0) throw new Error('ffmpeg failed; is it installed and on PATH?');
  console.log(`web-${name}.gif ${(fs.statSync(out).size / 1024).toFixed(0)} KB`);
}
