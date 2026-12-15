'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const http = require('node:http');
const { pathToFileURL } = require('node:url');
const { createCanvas, Image, loadImage } = require('../packages/easelkit');
const { assertMatchesFixture, pixelAt } = require('./helpers/compare.cjs');
const scenes = require('./helpers/scenes.cjs');

const code = (expected) => (err) => err.code === expected;

const GIF_1x1 = 'data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7';
const WEBP_1x1 = 'data:image/webp;base64,UklGRhoAAABXRUJQVlA4TA0AAAAvAAAAEAcQERGIiP4HAA==';

function tilePng() {
  return scenes.tile(createCanvas).toBuffer('image/png');
}

test('images scene matches the reference image', async () => {
  const image = await loadImage(tilePng());
  const canvas = createCanvas(260, 180);
  scenes.images(canvas.getContext('2d'), image);
  assertMatchesFixture(assert, canvas, 'images', { tolerance: 2 });
});

test('loadImage reads a Buffer and reports the natural size', async () => {
  const image = await loadImage(tilePng());
  assert.ok(image instanceof Image);
  assert.deepEqual([image.width, image.height, image.naturalWidth, image.naturalHeight], [32, 32, 32, 32]);
  assert.equal(image.complete, true);
});

test('loadImage reads a file path, a file URL and a Uint8Array', async () => {
  const file = path.join(fs.mkdtempSync(path.join(os.tmpdir(), 'easelkit-')), 'tile.png');
  fs.writeFileSync(file, tilePng());
  try {
    assert.equal((await loadImage(file)).width, 32);
    assert.equal((await loadImage(pathToFileURL(file).href)).height, 32);
    assert.equal((await loadImage(new Uint8Array(tilePng()))).width, 32);
    assert.equal((await loadImage(new Uint8Array(tilePng()).buffer)).width, 32);
  } finally {
    fs.rmSync(path.dirname(file), { recursive: true, force: true });
  }
});

test('data URIs: base64, percent-encoded and other formats', async () => {
  const png = tilePng();
  assert.equal((await loadImage(`data:image/png;base64,${png.toString('base64')}`)).width, 32);
  const encoded = [...png].map((b) => `%${b.toString(16).padStart(2, '0')}`).join('');
  assert.equal((await loadImage(`data:image/png,${encoded}`)).width, 32);
  assert.deepEqual([(await loadImage(GIF_1x1)).width, (await loadImage(WEBP_1x1)).width], [1, 1]);
  const jpeg = scenes.tile(createCanvas).toBuffer('image/jpeg', { quality: 0.9 });
  assert.equal((await loadImage(jpeg)).height, 32);
  await assert.rejects(loadImage('data:image/png;base64'), code('ERR_IMAGE_LOAD'));
});

test('loading from a local HTTP server, including headers and failures', async (t) => {
  const png = tilePng();
  let seenHeader;
  const server = http.createServer((req, res) => {
    seenHeader = req.headers['x-test'];
    if (req.url === '/tile.png') {
      res.writeHead(200, { 'content-type': 'image/png' });
      res.end(png);
    } else if (req.url === '/bad.png') {
      res.writeHead(200, { 'content-type': 'image/png' });
      res.end('this is not an image');
    } else {
      res.writeHead(404);
      res.end();
    }
  });
  await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
  t.after(() => server.close());
  const base = `http://127.0.0.1:${server.address().port}`;

  const image = await loadImage(`${base}/tile.png`, { headers: { 'x-test': 'yes' } });
  assert.equal(image.width, 32);
  assert.equal(seenHeader, 'yes');
  await assert.rejects(loadImage(`${base}/missing.png`), (e) => e.code === 'ERR_IMAGE_LOAD' && /404/.test(e.message));
  await assert.rejects(loadImage(`${base}/bad.png`), code('ERR_IMAGE_DECODE'));
  const controller = new AbortController();
  controller.abort();
  await assert.rejects(loadImage(`${base}/tile.png`, { signal: controller.signal }), code('ERR_IMAGE_LOAD'));
});

test('an unreachable URL rejects with ERR_IMAGE_LOAD', async () => {
  const server = http.createServer();
  await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
  const { port } = server.address();
  await new Promise((resolve) => server.close(resolve));
  await assert.rejects(loadImage(`http://127.0.0.1:${port}/x.png`), code('ERR_IMAGE_LOAD'));
});

test('bad sources are rejected with clear codes', async () => {
  await assert.rejects(loadImage(path.join(os.tmpdir(), 'easelkit-does-not-exist.png')), code('ERR_IMAGE_LOAD'));
  await assert.rejects(loadImage(''), code('ERR_IMAGE_LOAD'));
  await assert.rejects(loadImage(Buffer.alloc(0)), code('ERR_IMAGE_DECODE'));
  await assert.rejects(loadImage(Buffer.from('plain text')), code('ERR_IMAGE_DECODE'));
  await assert.rejects(loadImage(42), code('ERR_INVALID_ARGUMENT'));
  await assert.rejects(loadImage(null), code('ERR_INVALID_ARGUMENT'));
  const png = tilePng();
  await assert.rejects(loadImage(png.subarray(0, png.length - 20)), code('ERR_IMAGE_DECODE'));
  const corrupted = Buffer.from(png);
  corrupted.fill(0xff, 40, 80);
  await assert.rejects(loadImage(corrupted), code('ERR_IMAGE_DECODE'));
  await assert.rejects(loadImage(png, { retries: 3 }), code('ERR_UNSUPPORTED_OPTION'));
});

test('Image.src loads asynchronously and fires onload once', async () => {
  const image = new Image();
  const events = [];
  image.onload = () => events.push('load');
  image.onerror = () => events.push('error');
  assert.equal(image.complete, true, 'an image without a source counts as complete');
  image.src = tilePng();
  events.push('after-assignment');
  assert.equal(image.complete, false);
  assert.equal(image.width, 0);
  await image.decode();
  assert.deepEqual(events, ['after-assignment', 'load']);
  assert.equal(image.complete, true);
  assert.equal(image.width, 32);
});

test('onerror receives the error and complete turns true', async () => {
  const image = new Image();
  const failure = await new Promise((resolve) => {
    image.onerror = resolve;
    image.src = Buffer.from('nope');
  });
  assert.equal(failure.code, 'ERR_IMAGE_DECODE');
  assert.equal(image.complete, true);
  assert.equal(image.width, 0);
  await assert.rejects(image.decode(), code('ERR_IMAGE_DECODE'));
});

test('addEventListener and removeEventListener', async () => {
  const image = new Image();
  const calls = [];
  const kept = () => calls.push('kept');
  const removed = () => calls.push('removed');
  image.addEventListener('load', kept);
  image.addEventListener('load', removed);
  image.removeEventListener('load', removed);
  image.src = tilePng();
  await image.decode();
  assert.deepEqual(calls, ['kept']);
});

test('assigning src again cancels the previous load', async () => {
  const image = new Image();
  let loads = 0;
  image.onload = () => loads++;
  image.src = scenes.tile(createCanvas).toBuffer();
  image.src = GIF_1x1;
  await image.decode();
  await new Promise((resolve) => setTimeout(resolve, 20));
  assert.equal(loads, 1);
  assert.equal(image.width, 1, 'the last assignment wins');
});

test('many images load concurrently', async () => {
  const sources = Array.from({ length: 30 }, (_, i) => {
    const c = createCanvas(8 + i, 8);
    c.getContext('2d').fillRect(0, 0, 8 + i, 8);
    return c.toBuffer();
  });
  const images = await Promise.all(sources.map((s) => loadImage(s)));
  images.forEach((img, i) => assert.equal(img.width, 8 + i));
});

test('drawImage accepts three, five and nine arguments', async () => {
  const image = await loadImage(tilePng());
  const canvas = createCanvas(100, 100);
  const ctx = canvas.getContext('2d');
  ctx.drawImage(image, 2, 3);
  assert.deepEqual(pixelAt(canvas, 4, 5), [230, 57, 70, 255]);
  assert.equal(pixelAt(canvas, 1, 1)[3], 0);
  ctx.drawImage(image, 50, 0, 20, 20);
  assert.deepEqual(pixelAt(canvas, 52, 2), [230, 57, 70, 255]);
  assert.equal(pixelAt(canvas, 72, 2)[3], 0);
  ctx.drawImage(image, 16, 0, 16, 16, 0, 50, 32, 32);
  assert.deepEqual(pixelAt(canvas, 4, 54), [42, 157, 143, 255]);
  assert.throws(() => ctx.drawImage(image), code('ERR_INVALID_ARGUMENT'));
  assert.throws(() => ctx.drawImage(image, 1), code('ERR_INVALID_ARGUMENT'));
  assert.throws(() => ctx.drawImage(image, 1, 2, 3), code('ERR_INVALID_ARGUMENT'));
  assert.throws(() => ctx.drawImage(image, 1, 2, 3, 4, 5), code('ERR_INVALID_ARGUMENT'));
});

test('drawImage with non-finite numbers draws nothing', async () => {
  const image = await loadImage(tilePng());
  const canvas = createCanvas(40, 40);
  const ctx = canvas.getContext('2d');
  ctx.drawImage(image, NaN, 0);
  ctx.drawImage(image, 0, 0, Infinity, 5);
  ctx.drawImage(image, 0, 0, 0, 10);
  assert.equal(pixelAt(canvas, 5, 5)[3], 0);
});

test('drawImage rejects images that are not loaded and unknown sources', async () => {
  const ctx = createCanvas(10, 10).getContext('2d');
  const empty = new Image();
  assert.throws(() => ctx.drawImage(empty, 0, 0), code('ERR_IMAGE_NOT_LOADED'));
  const loading = new Image();
  loading.src = tilePng();
  assert.throws(() => ctx.drawImage(loading, 0, 0), code('ERR_IMAGE_NOT_LOADED'));
  await loading.decode();
  assert.doesNotThrow(() => ctx.drawImage(loading, 0, 0));
  const broken = new Image();
  broken.onerror = () => {};
  broken.src = Buffer.from('x');
  await broken.decode().catch(() => {});
  assert.throws(() => ctx.drawImage(broken, 0, 0), code('ERR_IMAGE_NOT_LOADED'));
  assert.throws(() => ctx.drawImage({}, 0, 0), code('ERR_INVALID_ARGUMENT'));
  assert.throws(() => ctx.drawImage(null, 0, 0), code('ERR_INVALID_ARGUMENT'));
  assert.throws(() => ctx.drawImage('image.png', 0, 0), code('ERR_INVALID_ARGUMENT'));
});

test('a canvas can be drawn onto another canvas and onto itself', () => {
  const source = createCanvas(10, 10);
  const sctx = source.getContext('2d');
  sctx.fillStyle = 'red';
  sctx.fillRect(0, 0, 10, 10);
  const target = createCanvas(30, 30);
  const tctx = target.getContext('2d');
  tctx.drawImage(source, 5, 5);
  assert.deepEqual(pixelAt(target, 8, 8), [255, 0, 0, 255]);
  tctx.drawImage(target, 5, 5, 10, 10, 15, 15, 10, 10);
  assert.deepEqual(pixelAt(target, 18, 18), [255, 0, 0, 255]);
  assert.throws(() => tctx.drawImage(createCanvas(0, 4), 0, 0), code('ERR_INVALID_ARGUMENT'));
});

test('disposed canvases cannot be drawn from or onto', () => {
  const a = createCanvas(4, 4);
  const b = createCanvas(4, 4);
  const bctx = b.getContext('2d');
  a.getContext('2d');
  a.dispose();
  assert.throws(() => bctx.drawImage(a, 0, 0), code('ERR_CANVAS_DISPOSED'));
});

test('image smoothing properties', () => {
  const ctx = createCanvas(4, 4).getContext('2d');
  assert.equal(ctx.imageSmoothingEnabled, true);
  assert.equal(ctx.imageSmoothingQuality, 'low');
  ctx.imageSmoothingEnabled = false;
  ctx.imageSmoothingQuality = 'high';
  ctx.imageSmoothingQuality = 'ultra';
  assert.deepEqual([ctx.imageSmoothingEnabled, ctx.imageSmoothingQuality], [false, 'high']);
  ctx.save();
  ctx.imageSmoothingEnabled = true;
  ctx.restore();
  assert.equal(ctx.imageSmoothingEnabled, false);
});

test('nearest-neighbour scaling keeps hard edges', async () => {
  const image = await loadImage(tilePng());
  const canvas = createCanvas(128, 128);
  const ctx = canvas.getContext('2d');
  ctx.imageSmoothingEnabled = false;
  ctx.drawImage(image, 0, 0, 128, 128);
  assert.deepEqual(pixelAt(canvas, 10, 10), [230, 57, 70, 255]);
  assert.deepEqual(pixelAt(canvas, 100, 10), [42, 157, 143, 255]);
});
