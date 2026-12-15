'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const { createCanvas, Canvas } = require('../packages/easelkit');
const { pixelAt, pixelsOf } = require('./helpers/compare.cjs');

const PNG_SIGNATURE = Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);

function code(expected) {
  return (err) => err.code === expected;
}

test('createCanvas reports its size', () => {
  const canvas = createCanvas(120, 80);
  assert.equal(canvas.width, 120);
  assert.equal(canvas.height, 80);
  assert.ok(canvas instanceof Canvas);
});

test('default size is 300x150 like the browser', () => {
  const canvas = new Canvas();
  assert.deepEqual([canvas.width, canvas.height], [300, 150]);
});

test('getContext returns one 2d context and null for other kinds', () => {
  const canvas = createCanvas(10, 10);
  assert.equal(canvas.getContext('2d'), canvas.getContext('2d'));
  assert.equal(canvas.getContext('webgl'), null);
  assert.equal(canvas.getContext('2d').canvas, canvas);
});

test('fillStyle reads back normalized and ignores invalid values', () => {
  const ctx = createCanvas(4, 4).getContext('2d');
  assert.equal(ctx.fillStyle, '#000000');
  ctx.fillStyle = 'Red';
  assert.equal(ctx.fillStyle, '#ff0000');
  ctx.fillStyle = 'rgba(0, 0, 255, 0.5)';
  assert.equal(ctx.fillStyle, 'rgba(0, 0, 255, 0.5)');
  ctx.fillStyle = 'not a color';
  assert.equal(ctx.fillStyle, 'rgba(0, 0, 255, 0.5)');
  ctx.fillStyle = '';
  assert.equal(ctx.fillStyle, 'rgba(0, 0, 255, 0.5)');
  ctx.fillStyle = undefined;
  assert.equal(ctx.fillStyle, 'rgba(0, 0, 255, 0.5)');
});

test('gradient assigned to fillStyle is returned by identity and survives save/restore', () => {
  const ctx = createCanvas(4, 4).getContext('2d');
  const gradient = ctx.createLinearGradient(0, 0, 4, 0);
  ctx.fillStyle = gradient;
  assert.equal(ctx.fillStyle, gradient);
  ctx.save();
  ctx.fillStyle = 'lime';
  assert.equal(ctx.fillStyle, '#00ff00');
  ctx.restore();
  assert.equal(ctx.fillStyle, gradient);
  ctx.restore();
  assert.equal(ctx.fillStyle, gradient);
});

test('numeric state properties validate like the specification', () => {
  const ctx = createCanvas(4, 4).getContext('2d');
  ctx.lineWidth = 5;
  ctx.lineWidth = -1;
  ctx.lineWidth = NaN;
  ctx.lineWidth = 0;
  assert.equal(ctx.lineWidth, 5);
  ctx.globalAlpha = 0.25;
  ctx.globalAlpha = 7;
  assert.equal(ctx.globalAlpha, 0.25);
  ctx.lineCap = 'round';
  ctx.lineCap = 'nonsense';
  assert.equal(ctx.lineCap, 'round');
  ctx.lineJoin = 'bevel';
  assert.equal(ctx.lineJoin, 'bevel');
  ctx.miterLimit = 3;
  assert.equal(ctx.miterLimit, 3);
  ctx.globalCompositeOperation = 'multiply';
  ctx.globalCompositeOperation = 'bogus';
  assert.equal(ctx.globalCompositeOperation, 'multiply');
  ctx.setLineDash([4, 2, 1]);
  assert.deepEqual(ctx.getLineDash(), [4, 2, 1, 4, 2, 1]);
  ctx.lineDashOffset = 2.5;
  assert.equal(ctx.lineDashOffset, 2.5);
});

test('non-finite arguments are ignored instead of corrupting state', () => {
  const canvas = createCanvas(10, 10);
  const ctx = canvas.getContext('2d');
  ctx.translate(NaN, 4);
  ctx.scale(Infinity, 1);
  ctx.fillRect(NaN, 0, 5, 5);
  ctx.fillRect(undefined, 0, 5, 5);
  ctx.fillStyle = 'red';
  ctx.fillRect(0, 0, 5, 5);
  assert.deepEqual(pixelAt(canvas, 2, 2), [255, 0, 0, 255]);
});

test('invalid enum and radius arguments throw with a code', () => {
  const ctx = createCanvas(10, 10).getContext('2d');
  assert.throws(() => ctx.fill('sideways'), code('ERR_INVALID_ARGUMENT'));
  assert.throws(() => ctx.clip('sideways'), code('ERR_INVALID_ARGUMENT'));
  assert.throws(() => ctx.arc(0, 0, -5, 0, 1), code('ERR_INDEX_SIZE'));
  assert.throws(() => ctx.ellipse(0, 0, 5, -1, 0, 0, 1), code('ERR_INDEX_SIZE'));
  assert.throws(() => ctx.arcTo(0, 0, 1, 1, -2), code('ERR_INDEX_SIZE'));
  assert.throws(() => ctx.roundRect(0, 0, 5, 5, -1), code('ERR_INDEX_SIZE'));
  assert.throws(() => ctx.roundRect(0, 0, 5, 5, [1, 2, 3, 4, 5]), code('ERR_INVALID_ARGUMENT'));
  assert.throws(() => ctx.setLineDash('4'), code('ERR_INVALID_ARGUMENT'));
});

test('gradient arguments are validated', () => {
  const ctx = createCanvas(10, 10).getContext('2d');
  const g = ctx.createLinearGradient(0, 0, 10, 0);
  assert.throws(() => g.addColorStop(2, 'red'), code('ERR_INDEX_SIZE'));
  assert.throws(() => g.addColorStop(0.5, 'nope'), code('ERR_INVALID_COLOR'));
  assert.throws(() => ctx.createLinearGradient(NaN, 0, 1, 1), code('ERR_INVALID_ARGUMENT'));
  assert.throws(() => ctx.createRadialGradient(0, 0, -1, 0, 0, 5), code('ERR_INDEX_SIZE'));
});

test('transform order: translate then scale', () => {
  const canvas = createCanvas(30, 30);
  const ctx = canvas.getContext('2d');
  ctx.translate(10, 10);
  ctx.scale(2, 2);
  ctx.fillRect(0, 0, 5, 5);
  assert.deepEqual(pixelAt(canvas, 15, 15), [0, 0, 0, 255]);
  assert.equal(pixelAt(canvas, 21, 15)[3], 0);
  ctx.resetTransform();
  ctx.setTransform(1, 0, 0, 1, 0, 0);
  ctx.fillStyle = 'red';
  ctx.fillRect(25, 25, 2, 2);
  assert.deepEqual(pixelAt(canvas, 26, 26), [255, 0, 0, 255]);
});

test('rotate by a quarter turn moves the rectangle', () => {
  const canvas = createCanvas(40, 40);
  const ctx = canvas.getContext('2d');
  ctx.translate(20, 20);
  ctx.rotate(Math.PI / 2);
  ctx.fillRect(0, 0, 10, 4);
  assert.equal(pixelAt(canvas, 18, 25)[3], 255);
  assert.equal(pixelAt(canvas, 25, 18)[3], 0);
});

test('encoding formats', () => {
  const canvas = createCanvas(16, 16);
  canvas.getContext('2d').fillRect(0, 0, 16, 16);
  const png = canvas.toBuffer();
  assert.deepEqual(png.subarray(0, 8), PNG_SIGNATURE);
  assert.deepEqual(canvas.toBuffer('image/png').subarray(0, 8), PNG_SIGNATURE);
  assert.deepEqual([...canvas.toBuffer('image/jpeg').subarray(0, 2)], [0xff, 0xd8]);
  assert.equal(canvas.toBuffer('raw').length, 16 * 16 * 4);
  assert.deepEqual([...canvas.toBuffer('raw').subarray(0, 4)], [0, 0, 0, 255]);
});

test('png round trip keeps unpremultiplied color', () => {
  const canvas = createCanvas(2, 1);
  const ctx = canvas.getContext('2d');
  ctx.fillStyle = 'rgba(255, 0, 0, 0.5)';
  ctx.fillRect(0, 0, 1, 1);
  const px = pixelAt(canvas, 0, 0);
  assert.deepEqual(px, [255, 0, 0, 128]);
  assert.deepEqual(pixelAt(canvas, 1, 0), [0, 0, 0, 0]);
});

test('jpeg composites over black and quality changes the size', () => {
  const canvas = createCanvas(64, 64);
  const ctx = canvas.getContext('2d');
  const g = ctx.createLinearGradient(0, 0, 64, 64);
  g.addColorStop(0, 'red');
  g.addColorStop(1, 'blue');
  ctx.fillStyle = g;
  ctx.fillRect(0, 0, 32, 64);
  const low = canvas.toBuffer('image/jpeg', { quality: 0.1 });
  const high = canvas.toBuffer('image/jpeg', { quality: 1 });
  assert.ok(low.length < high.length);
  assert.ok(canvas.toBuffer('image/jpeg').length > 0);
});

test('png compression level is accepted and 0 stores without compression', () => {
  const canvas = createCanvas(64, 64);
  canvas.getContext('2d').fillRect(0, 0, 64, 64);
  const stored = canvas.toBuffer('image/png', { compressionLevel: 0 });
  const packed = canvas.toBuffer('image/png', { compressionLevel: 9 });
  assert.ok(stored.length > packed.length);
});

test('encoding options and formats are validated', () => {
  const canvas = createCanvas(4, 4);
  assert.throws(() => canvas.toBuffer('image/gif'), code('ERR_UNSUPPORTED_FORMAT'));
  assert.throws(() => canvas.toBuffer('image/webp'), code('ERR_UNSUPPORTED_FORMAT'));
  assert.throws(() => canvas.toBuffer('image/png', { compressionLevel: 12 }), code('ERR_INVALID_ARGUMENT'));
  assert.throws(() => canvas.toBuffer('image/png', { palette: new Uint8ClampedArray(4) }), code('ERR_UNSUPPORTED_OPTION'));
  assert.throws(() => canvas.toBuffer('image/jpeg', { quality: 2 }), code('ERR_INVALID_ARGUMENT'));
  assert.throws(() => canvas.toBuffer('image/jpeg', { progressive: true }), code('ERR_UNSUPPORTED_OPTION'));
  assert.doesNotThrow(() => canvas.toBuffer('image/jpeg', { progressive: false, chromaSubsampling: true }));
});

test('toDataURL', () => {
  const canvas = createCanvas(8, 8);
  canvas.getContext('2d').fillRect(0, 0, 8, 8);
  const png = canvas.toDataURL();
  assert.match(png, /^data:image\/png;base64,/);
  assert.deepEqual(Buffer.from(png.split(',')[1], 'base64'), canvas.toBuffer());
  assert.match(canvas.toDataURL('image/jpeg', 0.5), /^data:image\/jpeg;base64,/);
  assert.match(canvas.toDataURL('image/unknown'), /^data:image\/png;base64,/);
  assert.equal(createCanvas(0, 5).toDataURL(), 'data:,');
});

test('toDataURL accepts a callback', async () => {
  const canvas = createCanvas(8, 8);
  const url = await new Promise((resolve, reject) =>
    canvas.toDataURL('image/png', (err, value) => (err ? reject(err) : resolve(value))),
  );
  assert.equal(url, canvas.toDataURL());
});

test('encode() resolves to the same bytes as toBuffer()', async () => {
  const canvas = createCanvas(32, 32);
  canvas.getContext('2d').fillRect(4, 4, 20, 20);
  assert.deepEqual(await canvas.encode('image/png'), canvas.toBuffer('image/png'));
  assert.deepEqual(await canvas.encode('image/jpeg', { quality: 0.9 }), canvas.toBuffer('image/jpeg', { quality: 0.9 }));
  assert.deepEqual(await canvas.encode('raw'), canvas.toBuffer('raw'));
});

test('callback style toBuffer delivers a buffer', async () => {
  const canvas = createCanvas(8, 8);
  const buf = await new Promise((resolve, reject) =>
    canvas.toBuffer((err, value) => (err ? reject(err) : resolve(value)), 'image/png'),
  );
  assert.deepEqual(buf, canvas.toBuffer());
});

test('encode reports errors as rejections with a code', async () => {
  await assert.rejects(createCanvas(0, 0).encode(), code('ERR_EMPTY_CANVAS'));
  await assert.rejects(createCanvas(4, 4).encode('image/gif'), code('ERR_UNSUPPORTED_FORMAT'));
  const failure = await new Promise((resolve) => createCanvas(0, 3).toBuffer((err) => resolve(err)));
  assert.equal(failure.code, 'ERR_EMPTY_CANVAS');
});

test('async encoding sees the pixels from the moment it was requested', async () => {
  const canvas = createCanvas(16, 16);
  const ctx = canvas.getContext('2d');
  ctx.fillStyle = 'red';
  ctx.fillRect(0, 0, 16, 16);
  const pending = canvas.encode('raw');
  ctx.fillStyle = 'blue';
  ctx.fillRect(0, 0, 16, 16);
  assert.deepEqual([...(await pending).subarray(0, 4)], [255, 0, 0, 255]);
  assert.deepEqual([...canvas.toBuffer('raw').subarray(0, 4)], [0, 0, 255, 255]);
});

test('streams produce the encoded image', async () => {
  const canvas = createCanvas(200, 200);
  const ctx = canvas.getContext('2d');
  const g = ctx.createLinearGradient(0, 0, 200, 200);
  g.addColorStop(0, 'red');
  g.addColorStop(1, 'blue');
  ctx.fillStyle = g;
  ctx.fillRect(0, 0, 200, 200);
  const chunks = [];
  for await (const chunk of canvas.createPNGStream()) chunks.push(chunk);
  assert.deepEqual(Buffer.concat(chunks), canvas.toBuffer('image/png'));
  const jpeg = [];
  for await (const chunk of canvas.createJPEGStream({ quality: 0.8 })) jpeg.push(chunk);
  assert.deepEqual(Buffer.concat(jpeg), canvas.toBuffer('image/jpeg', { quality: 0.8 }));
});

test('concurrent encoding of many canvases', async () => {
  const jobs = Array.from({ length: 24 }, (_, i) => {
    const canvas = createCanvas(64 + i, 64);
    const ctx = canvas.getContext('2d');
    ctx.fillStyle = `hsl(${i * 15}, 80%, 50%)`;
    ctx.fillRect(0, 0, 64 + i, 64);
    return canvas.encode('image/png').then((buf) => ({ buf, expected: canvas.toBuffer('image/png') }));
  });
  for (const { buf, expected } of await Promise.all(jobs)) assert.deepEqual(buf, expected);
});

test('concurrent encoding of one canvas while drawing', async () => {
  const canvas = createCanvas(128, 128);
  const ctx = canvas.getContext('2d');
  const pending = [];
  for (let i = 0; i < 20; i++) {
    ctx.fillStyle = `hsl(${i * 18}, 70%, 50%)`;
    ctx.fillRect(i * 6, 0, 6, 128);
    pending.push(canvas.encode('image/png'));
  }
  const results = await Promise.all(pending);
  for (const buf of results) assert.deepEqual(buf.subarray(0, 8), PNG_SIGNATURE);
});

test('size zero is allowed and drawing on it does nothing', () => {
  const canvas = createCanvas(0, 0);
  const ctx = canvas.getContext('2d');
  assert.doesNotThrow(() => {
    ctx.fillRect(0, 0, 10, 10);
    ctx.beginPath();
    ctx.arc(1, 1, 1, 0, 1);
    ctx.fill();
    ctx.stroke();
    ctx.clip();
  });
  assert.throws(() => canvas.toBuffer(), code('ERR_EMPTY_CANVAS'));
  assert.deepEqual([canvas.width, canvas.height], [0, 0]);
});

test('sizes outside the supported range are rejected', () => {
  assert.throws(() => createCanvas(100000, 10), code('ERR_INVALID_SIZE'));
  assert.throws(() => createCanvas(20000, 20000), code('ERR_INVALID_SIZE'));
  assert.throws(() => createCanvas(-1, 10), code('ERR_INVALID_SIZE'));
  assert.throws(() => createCanvas(NaN, 10), code('ERR_INVALID_SIZE'));
  assert.throws(() => createCanvas(Infinity, 10), code('ERR_INVALID_SIZE'));
  assert.throws(() => createCanvas(10, 10, 'hologram'), code('ERR_INVALID_ARGUMENT'));
});

test('a large canvas works', () => {
  const canvas = createCanvas(8000, 4000);
  const ctx = canvas.getContext('2d');
  ctx.fillStyle = 'red';
  ctx.fillRect(7990, 3990, 10, 10);
  assert.equal(canvas.toBuffer('raw').length, 8000 * 4000 * 4);
});

test('assigning width or height resets pixels and context state', () => {
  const canvas = createCanvas(10, 10);
  const ctx = canvas.getContext('2d');
  ctx.fillStyle = 'red';
  ctx.globalAlpha = 0.5;
  ctx.translate(5, 5);
  ctx.save();
  ctx.fillRect(0, 0, 3, 3);
  canvas.width = 12;
  assert.equal(canvas.width, 12);
  assert.equal(canvas.height, 10);
  assert.equal(ctx.fillStyle, '#000000');
  assert.equal(ctx.globalAlpha, 1);
  assert.equal(pixelAt(canvas, 6, 6)[3], 0);
  ctx.restore();
  assert.equal(ctx.fillStyle, '#000000');
  assert.throws(() => (canvas.height = -3), code('ERR_INVALID_SIZE'));
  assert.equal(canvas.height, 10);
  canvas.height = 3.9;
  assert.equal(canvas.height, 3);
});

test('using a disposed canvas fails with a clear error', async () => {
  const canvas = createCanvas(10, 10);
  const ctx = canvas.getContext('2d');
  canvas.dispose();
  assert.equal(canvas.disposed, true);
  assert.throws(() => ctx.fillRect(0, 0, 1, 1), code('ERR_CANVAS_DISPOSED'));
  assert.throws(() => ctx.fillStyle = 'red', code('ERR_CANVAS_DISPOSED'));
  assert.throws(() => canvas.toBuffer(), code('ERR_CANVAS_DISPOSED'));
  assert.throws(() => canvas.width, code('ERR_CANVAS_DISPOSED'));
  assert.throws(() => canvas.getContext('2d'), code('ERR_CANVAS_DISPOSED'));
  await assert.rejects(async () => canvas.encode(), code('ERR_CANVAS_DISPOSED'));
  assert.doesNotThrow(() => canvas.dispose());
});

test('dispose while an encode is running does not break the encode', async () => {
  const canvas = createCanvas(256, 256);
  canvas.getContext('2d').fillRect(0, 0, 256, 256);
  const pending = canvas.encode('image/png');
  canvas.dispose();
  assert.deepEqual((await pending).subarray(0, 8), PNG_SIGNATURE);
});

test('explicit resource management disposes the canvas', () => {
  const canvas = createCanvas(4, 4);
  canvas[Symbol.dispose]();
  assert.equal(canvas.disposed, true);
});

test('pdf streams only exist on pdf canvases', () => {
  assert.throws(() => createCanvas(10, 10).createPDFStream(), code('ERR_UNSUPPORTED_FORMAT'));
});

test('ES module entry exposes the same API', async () => {
  const esm = await import('../packages/easelkit/index.mjs');
  assert.equal(typeof esm.createCanvas, 'function');
  assert.equal(esm.Canvas, Canvas);
  assert.equal(esm.default.createCanvas, createCanvas);
});

test('raw output is premultiplied RGBA', () => {
  const canvas = createCanvas(1, 1);
  const ctx = canvas.getContext('2d');
  ctx.fillStyle = 'rgba(255, 0, 0, 0.5)';
  ctx.fillRect(0, 0, 1, 1);
  assert.deepEqual([...canvas.toBuffer('raw')], [128, 0, 0, 128]);
  assert.equal(pixelsOf(canvas).data[3], 128);
});

test('context options that cannot be honored are rejected', () => {
  const canvas = createCanvas(4, 4);
  assert.throws(() => canvas.getContext('2d', { pixelFormat: 'RGB24' }), code('ERR_UNSUPPORTED_OPTION'));
  assert.throws(() => canvas.getContext('2d', { pixelFormat: 'A8' }), code('ERR_UNSUPPORTED_OPTION'));
  assert.throws(() => canvas.getContext('2d', { alpha: false }), code('ERR_UNSUPPORTED_OPTION'));
  assert.throws(() => canvas.getContext('2d', { colorSpace: 'display-p3' }), code('ERR_UNSUPPORTED_OPTION'));
  assert.ok(canvas.getContext('2d', { pixelFormat: 'RGBA32', alpha: true, willReadFrequently: true }));
});
