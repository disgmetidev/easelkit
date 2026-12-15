import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { createRequire } from 'node:module';
import { fileURLToPath, pathToFileURL } from 'node:url';

const require = createRequire(import.meta.url);
const here = path.dirname(fileURLToPath(import.meta.url));
const dist = path.join(here, '..', 'packages', 'easelkit-web', 'dist');
const built = fs.existsSync(path.join(dist, 'index.js'));
const skip = built ? false : 'run `npm run build:web` first';

const scenes = require('./helpers/scenes.cjs');
const node = require('../packages/easelkit');
const { registerTestFonts, FONT_DIR } = require('./helpers/fonts.cjs');
registerTestFonts();

let web;
if (built) {
  globalThis.EASELKIT_WASM = fs.readFileSync(path.join(dist, 'easelkit_wasm_bg.wasm'));
  web = await import(pathToFileURL(path.join(dist, 'index.js')).href);
  for (const file of ['DejaVuSans.ttf', 'DejaVuSans-Bold.ttf', 'DejaVuSans-Oblique.ttf']) {
    web.GlobalFonts.register(fs.readFileSync(path.join(FONT_DIR, file)));
  }
}

function raw(lib, width, height, draw) {
  const canvas = lib.createCanvas(width, height);
  draw(canvas.getContext('2d'), lib);
  return canvas.toBuffer('raw');
}

function samePixels(name, width, height, draw) {
  test(`wasm and native render the same pixels: ${name}`, { skip }, () => {
    const a = raw(node, width, height, draw);
    const b = raw(web, width, height, draw);
    assert.equal(b.length, a.length);
    let differing = 0;
    for (let i = 0; i < a.length; i++) if (a[i] !== b[i]) differing++;
    assert.equal(differing, 0, `${differing} bytes differ`);
  });
}

samePixels('shapes', 200, 140, (ctx) => scenes.shapes(ctx));
samePixels('gradients', 200, 140, (ctx) => scenes.gradients(ctx));
samePixels('strokes', 240, 200, (ctx) => scenes.strokes(ctx));
samePixels('clipping', 200, 140, (ctx) => scenes.clipping(ctx));
samePixels('text', 320, 240, (ctx) => scenes.text(ctx));
samePixels('effects', 320, 200, (ctx, lib) => scenes.effects(ctx, lib.createCanvas, lib.Path2D));
samePixels('images', 260, 180, (ctx, lib) => scenes.images(ctx, scenes.tile(lib.createCanvas)));

test('wasm canvas encodes PNG and JPEG and round-trips through loadImage', { skip }, async () => {
  const canvas = web.createCanvas(20, 10);
  const ctx = canvas.getContext('2d');
  ctx.fillStyle = '#336699';
  ctx.fillRect(0, 0, 20, 10);
  const png = canvas.toBuffer('image/png');
  assert.equal(png.subarray(1, 4).toString(), 'PNG');
  assert.equal((await canvas.encode('image/jpeg')).readUInt16BE(0), 0xffd8);
  assert.match(canvas.toDataURL(), /^data:image\/png;base64,/);
  const image = await web.loadImage(png);
  assert.equal(image.width, 20);
  const copy = web.createCanvas(20, 10);
  copy.getContext('2d').drawImage(image, 0, 0);
  assert.deepEqual(copy.toBuffer('raw'), canvas.toBuffer('raw'));
});

test('wasm errors carry their codes', { skip }, async () => {
  const canvas = web.createCanvas(10, 10);
  const ctx = canvas.getContext('2d');
  assert.throws(() => web.createCanvas(-1, 5), { code: 'ERR_INVALID_SIZE' });
  await assert.rejects(web.loadImage(Buffer.from('not an image')), { code: 'ERR_IMAGE_DECODE' });
  canvas.dispose();
  assert.throws(() => ctx.fillRect(0, 0, 1, 1), { code: 'ERR_CANVAS_DISPOSED' });
  const small = web.createCanvas(4, 4).getContext('2d');
  small.fillStyle = '#102030';
  small.fillRect(0, 0, 4, 4);
  assert.deepEqual([...small.getImageData(1, 1, 1, 1).data], [16, 32, 48, 255]);
});

test('wasm builds svg and pdf documents', { skip }, async () => {
  const pdf = web.createCanvas(100, 100, 'pdf');
  pdf.getContext('2d').fillRect(10, 10, 50, 50);
  const bytes = pdf.toBuffer('application/pdf', { title: 'Web' });
  assert.equal(bytes.subarray(0, 5).toString(), '%PDF-');
  assert.match(bytes.toString('latin1'), /Web/);
  const svg = web.createCanvas(10, 10, 'svg');
  svg.getContext('2d').fillRect(0, 0, 5, 5);
  assert.match(svg.toBuffer().toString(), /^<svg/);
  const image = await web.loadImage(Buffer.from('<svg xmlns="http://www.w3.org/2000/svg" width="4" height="3"><rect width="4" height="3" fill="red"/></svg>'));
  assert.equal(image.height, 3);
});

test('browser-only gaps are reported, not faked', { skip }, () => {
  assert.throws(() => web.GlobalFonts.loadSystemFonts(), { code: 'ERR_NOT_IMPLEMENTED' });
  assert.throws(() => web.GlobalFonts.loadFontsFromDir('/x'), { code: 'ERR_NOT_IMPLEMENTED' });
  assert.throws(() => web.createCanvas(5, 5).createPNGStream(), { code: 'ERR_NOT_IMPLEMENTED' });
  assert.throws(() => web.registerFont('/x.ttf', { family: 'x' }), { code: 'ERR_FONT_LOAD' });
});
