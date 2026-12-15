'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { createCanvas, loadImage } = require('../packages/easelkit');
const { diffImages, pixelsOf, pixelAt } = require('./helpers/compare.cjs');
const { registerTestFonts } = require('./helpers/fonts.cjs');
const scenes = require('./helpers/scenes.cjs');

registerTestFonts();

const code = (expected) => (err) => err.code === expected;

const RED_SQUARE = '<svg xmlns="http://www.w3.org/2000/svg" width="8" height="6"><rect width="4" height="6" fill="#ff0000"/></svg>';

async function renderDocument(canvas) {
  const image = await loadImage(canvas.toBuffer());
  const target = createCanvas(canvas.width, canvas.height);
  target.getContext('2d').drawImage(image, 0, 0);
  return pixelsOf(target);
}

function raster(width, height, draw) {
  const canvas = createCanvas(width, height);
  draw(canvas.getContext('2d'));
  return pixelsOf(canvas);
}

test('SVG images load from a Buffer, a data URI and a file', async () => {
  const fromBuffer = await loadImage(Buffer.from(RED_SQUARE));
  assert.equal(fromBuffer.width, 8);
  assert.equal(fromBuffer.height, 6);

  const uri = `data:image/svg+xml;base64,${Buffer.from(RED_SQUARE).toString('base64')}`;
  const fromUri = await loadImage(uri);
  assert.equal(fromUri.naturalWidth, 8);

  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'easelkit-svg-'));
  const file = path.join(dir, 'square.svg');
  fs.writeFileSync(file, RED_SQUARE);
  try {
    assert.equal((await loadImage(file)).height, 6);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }

  const canvas = createCanvas(10, 10);
  const ctx = canvas.getContext('2d');
  ctx.drawImage(fromBuffer, 1, 1);
  assert.deepEqual(pixelAt(canvas, 2, 2), [255, 0, 0, 255]);
  assert.equal(pixelAt(canvas, 7, 2)[3], 0);
});

test('invalid SVG documents fail with ERR_IMAGE_DECODE', async () => {
  await assert.rejects(loadImage(Buffer.from('<svg xmlns="http://www.w3.org/2000/svg"')), code('ERR_IMAGE_DECODE'));
  await assert.rejects(
    loadImage(Buffer.from('<svg xmlns="http://www.w3.org/2000/svg" width="0" height="4"/>')),
    code('ERR_IMAGE_DECODE'),
  );
  await assert.rejects(
    loadImage(Buffer.from('<svg xmlns="http://www.w3.org/2000/svg" width="99999" height="99999"/>')),
    code('ERR_IMAGE_DECODE'),
  );
});

test('SVG text is drawn with the registered fonts', async () => {
  const svg =
    '<svg xmlns="http://www.w3.org/2000/svg" width="90" height="30">' +
    '<text x="2" y="22" font-family="DejaVu Sans" font-size="20" fill="#000">Hi</text></svg>';
  const image = await loadImage(Buffer.from(svg));
  const canvas = createCanvas(90, 30);
  canvas.getContext('2d').drawImage(image, 0, 0);
  const { data } = pixelsOf(canvas);
  assert.ok(data.some((v, i) => i % 4 === 3 && v > 200), 'text produced opaque pixels');
});

test('SVG images do not read local files or URLs', async () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'easelkit-svg-'));
  const dot = path.join(dir, 'dot.png');
  const png = createCanvas(2, 2);
  png.getContext('2d').fillRect(0, 0, 2, 2);
  fs.writeFileSync(dot, png.toBuffer('image/png'));
  try {
    const href = dot.replace(/\\/g, '/');
    const svg =
      '<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="4" height="4">' +
      `<image xlink:href="${href}" width="4" height="4"/><image xlink:href="http://127.0.0.1:9/x.png" width="4" height="4"/></svg>`;
    const image = await loadImage(Buffer.from(svg));
    const canvas = createCanvas(4, 4);
    canvas.getContext('2d').drawImage(image, 0, 0);
    assert.equal(pixelAt(canvas, 2, 2)[3], 0);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test('canvas types are exposed and validated', () => {
  assert.equal(createCanvas(10, 10).type, 'image');
  assert.equal(createCanvas(10, 10, 'svg').type, 'svg');
  assert.equal(createCanvas(10, 10, 'pdf').type, 'pdf');
  assert.throws(() => createCanvas(10, 10, 'gif'), code('ERR_INVALID_ARGUMENT'));
});

const SCENES = [
  ['shapes', 200, 140, (ctx) => scenes.shapes(ctx)],
  ['gradients', 200, 150, (ctx) => scenes.gradients(ctx, { conic: false })],
  ['strokes', 200, 140, (ctx) => scenes.strokes(ctx)],
  ['clipping', 200, 140, (ctx) => scenes.clipping(ctx)],
  ['text', 320, 240, (ctx) => scenes.text(ctx)],
];

for (const [name, width, height, draw] of SCENES) {
  test(`svg canvas renders the ${name} scene like the raster canvas`, async () => {
    const svg = createCanvas(width, height, 'svg');
    draw(svg.getContext('2d'));
    const got = await renderDocument(svg);
    const want = raster(width, height, draw);
    const result = diffImages(got, want, { tolerance: 48, maxDiffPixels: Math.round(width * height * 0.01) });
    assert.ok(result.ok, `${name}: ${result.reason ?? `${result.count} pixels differ by more than 48`}`);
  });
}

test('svg canvas draws images and respects smoothing', async () => {
  const image = await loadImage(scenes.tile(createCanvas).toBuffer('image/png'));
  const draw = (ctx) => {
    ctx.fillStyle = '#f1faee';
    ctx.fillRect(0, 0, 260, 180);
    ctx.drawImage(image, 5, 5);
    ctx.drawImage(image, 45, 5, 64, 64);
    ctx.imageSmoothingEnabled = false;
    ctx.drawImage(image, 115, 5, 64, 64);
    ctx.imageSmoothingEnabled = true;
    ctx.drawImage(image, 8, 8, 16, 16, 185, 5, 64, 64);
    ctx.save();
    ctx.translate(50, 130);
    ctx.rotate(Math.PI / 6);
    ctx.globalAlpha = 0.6;
    ctx.drawImage(image, -20, -20, 40, 40);
    ctx.restore();
    ctx.drawImage(image, 100, 100, 40, 40, 140, 90, -60, 60);
  };
  const svg = createCanvas(260, 180, 'svg');
  draw(svg.getContext('2d'));
  const got = await renderDocument(svg);
  const want = raster(260, 180, draw);
  const result = diffImages(got, want, { tolerance: 64, maxDiffPixels: 260 * 180 * 0.02 });
  assert.ok(result.ok, `${result.reason ?? `${result.count} pixels differ`}`);
});

test('svg output is deterministic and text becomes outlines', () => {
  const draw = () => {
    const canvas = createCanvas(160, 60, 'svg');
    const ctx = canvas.getContext('2d');
    ctx.font = '24px DejaVu Sans';
    ctx.fillText('easel', 4, 36);
    return canvas.toBuffer().toString('utf8');
  };
  const first = draw();
  assert.equal(draw(), first);
  assert.ok(first.startsWith('<svg '));
  assert.ok(!first.includes('<text'));
  assert.ok(first.includes('<path'));
});

test('svg canvas output forms agree', async () => {
  const canvas = createCanvas(40, 30, 'svg');
  canvas.getContext('2d').fillRect(2, 2, 10, 10);
  const sync = canvas.toBuffer();
  assert.deepEqual(sync, canvas.toBuffer('image/svg+xml'));
  assert.deepEqual(await canvas.encode(), sync);
  const viaCallback = await new Promise((resolve, reject) => canvas.toBuffer((err, buf) => (err ? reject(err) : resolve(buf))));
  assert.deepEqual(viaCallback, sync);
  assert.equal(canvas.toDataURL(), `data:image/svg+xml;base64,${sync.toString('base64')}`);
  assert.throws(() => canvas.toBuffer('image/png'), code('ERR_UNSUPPORTED_FORMAT'));
  assert.throws(() => canvas.toBuffer('application/pdf'), code('ERR_UNSUPPORTED_FORMAT'));
  assert.throws(() => canvas.toBuffer(undefined, { title: 'x' }), code('ERR_UNSUPPORTED_OPTION'));
});

test('later drawing does not change a buffer that was already taken', async () => {
  const canvas = createCanvas(20, 20, 'svg');
  const ctx = canvas.getContext('2d');
  ctx.fillRect(0, 0, 5, 5);
  const pending = canvas.encode();
  ctx.fillRect(10, 10, 5, 5);
  const early = (await pending).toString('utf8');
  assert.equal(early.match(/<path/g).length, 1);
  assert.equal(canvas.toBuffer().toString('utf8').match(/<path/g).length, 2);
});

test('changing the size clears an svg canvas', () => {
  const canvas = createCanvas(20, 20, 'svg');
  canvas.getContext('2d').fillRect(0, 0, 5, 5);
  canvas.width = 50;
  const text = canvas.toBuffer().toString('utf8');
  assert.ok(text.includes('width="50" height="20"'));
  assert.ok(!text.includes('<path'));
});

test('pdf canvas writes a valid document', async () => {
  const canvas = createCanvas(200, 140, 'pdf');
  scenes.gradients(canvas.getContext('2d'), { conic: false });
  const pdf = canvas.toBuffer();
  assert.equal(pdf.subarray(0, 5).toString(), '%PDF-');
  assert.ok(pdf.subarray(-8).toString().includes('%%EOF'));
  assert.ok(pdf.includes('/MediaBox'));
  assert.deepEqual(canvas.toBuffer('application/pdf'), pdf);
  assert.deepEqual(await canvas.encode('application/pdf'), pdf);
  assert.equal(canvas.toDataURL().slice(0, 28), 'data:application/pdf;base64,');
});

test('pdf metadata is written', () => {
  const canvas = createCanvas(50, 50, 'pdf');
  canvas.getContext('2d').fillRect(0, 0, 10, 10);
  const pdf = canvas
    .toBuffer('application/pdf', {
      title: 'Report',
      author: 'Someone',
      subject: 'Testing',
      keywords: 'a, b',
      creator: 'tests',
      creationDate: new Date(Date.UTC(2024, 0, 2, 3, 4, 5)),
      modDate: new Date(Date.UTC(2025, 5, 6, 7, 8, 9)),
    })
    .toString('latin1');
  assert.match(pdf, /\/Title \(Report\)/);
  assert.match(pdf, /\/Author \(Someone\)/);
  assert.match(pdf, /\/CreationDate \(D:20240102030405Z\)/);
  assert.match(pdf, /\/ModDate \(D:20250606070809Z\)/);
  assert.match(pdf, /\/Producer \(easelkit\)/);
});

test('pdf options are validated', () => {
  const canvas = createCanvas(10, 10, 'pdf');
  assert.throws(() => canvas.toBuffer('application/pdf', { title: 5 }), code('ERR_INVALID_ARGUMENT'));
  assert.throws(() => canvas.toBuffer('application/pdf', { creationDate: 'today' }), code('ERR_INVALID_ARGUMENT'));
  assert.throws(() => canvas.toBuffer('application/pdf', { creationDate: new Date(NaN) }), code('ERR_INVALID_ARGUMENT'));
  assert.throws(() => canvas.toBuffer('application/pdf', { compress: true }), code('ERR_UNSUPPORTED_OPTION'));
  assert.throws(() => canvas.toBuffer('application/pdf', null), code('ERR_INVALID_ARGUMENT'));
  assert.throws(() => canvas.toBuffer('image/png'), code('ERR_UNSUPPORTED_FORMAT'));
});

test('pdf pages: addPage keeps state and accepts a size', () => {
  const canvas = createCanvas(100, 100, 'pdf');
  const ctx = canvas.getContext('2d');
  ctx.fillStyle = '#336699';
  ctx.fillRect(0, 0, 10, 10);
  ctx.addPage();
  ctx.fillRect(0, 0, 20, 20);
  ctx.addPage(300, 50);
  ctx.fillRect(0, 0, 30, 30);
  const text = canvas.toBuffer().toString('latin1');
  assert.match(text, /\/Count 3/);
  assert.ok(text.includes('/MediaBox [0 0 100 100]'));
  assert.ok(text.includes('/MediaBox [0 0 300 50]'));
  assert.throws(() => ctx.addPage(-1, 5), code('ERR_INVALID_SIZE'));
  assert.throws(() => createCanvas(10, 10).getContext('2d').addPage(), code('ERR_NOT_IMPLEMENTED'));
  assert.throws(() => createCanvas(10, 10, 'svg').getContext('2d').addPage(), code('ERR_NOT_IMPLEMENTED'));
});

test('createPDFStream yields the same bytes as toBuffer', async () => {
  const canvas = createCanvas(120, 80, 'pdf');
  scenes.shapes(canvas.getContext('2d'));
  const chunks = [];
  for await (const chunk of canvas.createPDFStream({ title: 'streamed' })) chunks.push(chunk);
  assert.deepEqual(Buffer.concat(chunks), canvas.toBuffer('application/pdf', { title: 'streamed' }));
  assert.throws(() => createCanvas(10, 10).createPDFStream(), code('ERR_UNSUPPORTED_FORMAT'));
  assert.throws(() => createCanvas(10, 10, 'svg').createPDFStream(), code('ERR_UNSUPPORTED_FORMAT'));
});

test('a pdf canvas with no size cannot be written', () => {
  const canvas = createCanvas(0, 10, 'pdf');
  assert.throws(() => canvas.toBuffer(), code('ERR_EMPTY_CANVAS'));
  const svg = createCanvas(0, 0, 'svg');
  assert.ok(svg.toBuffer().toString().startsWith('<svg '));
});

test('vector canvases reject what they cannot represent', () => {
  for (const type of ['svg', 'pdf']) {
    const canvas = createCanvas(40, 40, type);
    const ctx = canvas.getContext('2d');

    assert.throws(() => { ctx.shadowBlur = 4; }, code('ERR_NOT_IMPLEMENTED'));
    assert.throws(() => { ctx.shadowOffsetX = 2; }, code('ERR_NOT_IMPLEMENTED'));
    assert.throws(() => { ctx.shadowOffsetY = -2; }, code('ERR_NOT_IMPLEMENTED'));
    assert.throws(() => { ctx.filter = 'blur(2px)'; }, code('ERR_NOT_IMPLEMENTED'));
    assert.throws(() => { ctx.globalCompositeOperation = 'multiply'; }, code('ERR_NOT_IMPLEMENTED'));
    assert.throws(() => { ctx.fillStyle = ctx.createConicGradient(0, 5, 5); }, code('ERR_NOT_IMPLEMENTED'));
    const tile = createCanvas(4, 4);
    assert.throws(() => { ctx.fillStyle = ctx.createPattern(tile, 'repeat'); }, code('ERR_NOT_IMPLEMENTED'));
    assert.throws(() => { ctx.strokeStyle = ctx.createPattern(tile, 'repeat'); }, code('ERR_NOT_IMPLEMENTED'));
    assert.throws(() => ctx.getImageData(0, 0, 1, 1), code('ERR_NOT_IMPLEMENTED'));
    assert.throws(() => ctx.putImageData(ctx.createImageData(1, 1), 0, 0), code('ERR_NOT_IMPLEMENTED'));
    assert.throws(() => ctx.drawImage(createCanvas(2, 2, type), 0, 0), code('ERR_NOT_IMPLEMENTED'));
    assert.throws(() => ctx.createPattern(createCanvas(2, 2, type), 'repeat'), code('ERR_NOT_IMPLEMENTED'));
    assert.throws(() => ctx.clearRect(0, 0, 5, 5), code('ERR_NOT_IMPLEMENTED'));
    assert.throws(() => canvas.createPNGStream(), code('ERR_UNSUPPORTED_FORMAT'));
    assert.throws(() => canvas.createJPEGStream(), code('ERR_UNSUPPORTED_FORMAT'));

    // Values that change nothing are accepted.
    ctx.shadowBlur = 0;
    ctx.shadowOffsetX = 0;
    ctx.filter = 'none';
    ctx.globalCompositeOperation = 'source-over';
    ctx.shadowColor = 'red';
    ctx.clearRect(0, 0, 40, 40);
    assert.equal(ctx.fillStyle, '#000000');
  }
});

test('an image canvas can be drawn onto a vector canvas', async () => {
  const source = createCanvas(4, 4);
  const sctx = source.getContext('2d');
  sctx.fillStyle = '#00ff00';
  sctx.fillRect(0, 0, 4, 4);
  const svg = createCanvas(20, 20, 'svg');
  svg.getContext('2d').drawImage(source, 3, 3, 8, 8);
  const got = await renderDocument(svg);
  const i = (6 * 20 + 6) * 4;
  assert.deepEqual([...got.data.slice(i, i + 4)], [0, 255, 0, 255]);
});

test('clearRect over the whole page empties a vector canvas', () => {
  const canvas = createCanvas(30, 30, 'svg');
  const ctx = canvas.getContext('2d');
  ctx.fillRect(0, 0, 10, 10);
  ctx.clearRect(0, 0, 30, 30);
  assert.ok(!canvas.toBuffer().includes('<path'));
});

test('clip, alpha and gradients are written to svg', () => {
  const canvas = createCanvas(60, 60, 'svg');
  const ctx = canvas.getContext('2d');
  ctx.beginPath();
  ctx.arc(30, 30, 20, 0, Math.PI * 2);
  ctx.clip();
  const gradient = ctx.createLinearGradient(0, 0, 60, 0);
  gradient.addColorStop(0, 'rgba(255, 0, 0, 0.5)');
  gradient.addColorStop(1, 'blue');
  ctx.globalAlpha = 0.5;
  ctx.fillStyle = gradient;
  ctx.fillRect(0, 0, 60, 60);
  const text = canvas.toBuffer().toString();
  assert.match(text, /<clipPath id="c\d+">/);
  assert.match(text, /<linearGradient id="g\d+" gradientUnits="userSpaceOnUse"/);
  assert.match(text, /stop-opacity="0\.50\d*"/);
  assert.match(text, /fill-opacity="0\.5"/);
});

test('gradients stay live on vector canvases', () => {
  const canvas = createCanvas(20, 20, 'svg');
  const ctx = canvas.getContext('2d');
  const gradient = ctx.createLinearGradient(0, 0, 20, 0);
  ctx.fillStyle = gradient;
  ctx.fillRect(0, 0, 20, 20);
  assert.ok(!canvas.toBuffer().includes('<path'), 'a gradient without stops paints nothing');
  gradient.addColorStop(0, 'red');
  gradient.addColorStop(1, 'blue');
  ctx.fillRect(0, 0, 20, 20);
  assert.ok(canvas.toBuffer().includes('<linearGradient'));
});

test('using a disposed vector canvas throws', () => {
  const canvas = createCanvas(10, 10, 'pdf');
  const ctx = canvas.getContext('2d');
  canvas.dispose();
  assert.throws(() => canvas.toBuffer(), code('ERR_CANVAS_DISPOSED'));
  assert.throws(() => ctx.fillRect(0, 0, 1, 1), code('ERR_CANVAS_DISPOSED'));
});

test('many large documents can be written at the same time', async () => {
  const jobs = Array.from({ length: 8 }, (_, i) => {
    const canvas = createCanvas(300, 300, i % 2 ? 'svg' : 'pdf');
    const ctx = canvas.getContext('2d');
    for (let n = 0; n < 200; n++) {
      ctx.fillStyle = `hsl(${n * 7}, 70%, 50%)`;
      ctx.fillRect((n * 13) % 280, (n * 29) % 280, 20, 20);
    }
    return canvas.encode();
  });
  const results = await Promise.all(jobs);
  for (const buffer of results) assert.ok(buffer.length > 1000);
});
