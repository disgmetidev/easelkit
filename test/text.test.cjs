'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { createCanvas, GlobalFonts, registerFont, deregisterAllFonts, TextMetrics } = require('../packages/easelkit');
const { assertMatchesFixture, pixelsOf } = require('./helpers/compare.cjs');
const { registerTestFonts, FONT_DIR } = require('./helpers/fonts.cjs');
const scenes = require('./helpers/scenes.cjs');

registerTestFonts();

const code = (expected) => (err) => err.code === expected;

function inkBox(canvas) {
  const { width, height, data } = pixelsOf(canvas);
  let box = null;
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      if (data[(y * width + x) * 4 + 3] > 0) {
        box ??= [x, y, x, y];
        box = [Math.min(box[0], x), Math.min(box[1], y), Math.max(box[2], x), Math.max(box[3], y)];
      }
    }
  }
  return box;
}

test('text scene matches the reference image', () => {
  const canvas = createCanvas(320, 240);
  scenes.text(canvas.getContext('2d'));
  assertMatchesFixture(assert, canvas, 'text', { tolerance: 2 });
});

test('registered fonts are listed with their faces', () => {
  assert.ok(GlobalFonts.has('DejaVu Sans'));
  assert.ok(!GlobalFonts.has('Nonexistent Family'));
  const sans = GlobalFonts.families.find((f) => f.family === 'DejaVu Sans');
  assert.ok(sans);
  assert.ok(sans.styles.some((s) => s.weight === 400 && s.style === 'normal'));
  assert.ok(sans.styles.some((s) => s.weight === 700));
  assert.ok(sans.styles.some((s) => s.style !== 'normal'));
});

test('GlobalFonts.register accepts buffers and aliases', () => {
  const data = fs.readFileSync(path.join(FONT_DIR, 'DejaVuSans.ttf'));
  assert.deepEqual(GlobalFonts.register(data, 'Alias One'), ['Alias One']);
  assert.deepEqual(GlobalFonts.register(new Uint8Array(data), 'Alias Two', { weight: 'bold' }), ['Alias Two']);
  assert.ok(GlobalFonts.has('alias one'));
  const ctx = createCanvas(10, 10).getContext('2d');
  ctx.font = '20px "Alias One"';
  assert.ok(ctx.measureText('abc').width > 20);
});

test('registerFont follows the node-canvas signature', () => {
  registerFont(path.join(FONT_DIR, 'DejaVuSans-Bold.ttf'), { family: 'Legacy', weight: 'bold' });
  const legacy = GlobalFonts.families.find((f) => f.family === 'Legacy');
  assert.equal(legacy.styles[0].weight, 700);
  assert.throws(() => registerFont(path.join(FONT_DIR, 'DejaVuSans.ttf')), code('ERR_INVALID_ARGUMENT'));
  assert.throws(() => registerFont(path.join(FONT_DIR, 'DejaVuSans.ttf'), { family: 'x', weight: 'heavy' }), code('ERR_INVALID_ARGUMENT'));
  assert.throws(() => registerFont(path.join(FONT_DIR, 'DejaVuSans.ttf'), { family: 'x', style: 'wavy' }), code('ERR_INVALID_ARGUMENT'));
});

test('bad font input fails with ERR_FONT_LOAD or ERR_INVALID_ARGUMENT', () => {
  assert.throws(() => GlobalFonts.register(Buffer.from('definitely not a font')), code('ERR_FONT_LOAD'));
  assert.throws(() => GlobalFonts.register(Buffer.alloc(0)), code('ERR_FONT_LOAD'));
  assert.throws(() => GlobalFonts.registerFromPath(path.join(FONT_DIR, 'missing.ttf')), code('ERR_FONT_LOAD'));
  assert.throws(() => GlobalFonts.register('a string'), code('ERR_INVALID_ARGUMENT'));
  const truncated = fs.readFileSync(path.join(FONT_DIR, 'DejaVuSans.ttf')).subarray(0, 200);
  assert.throws(() => GlobalFonts.register(truncated), code('ERR_FONT_LOAD'));
});

test('loadFontsFromDir returns the number of faces added', () => {
  assert.ok(GlobalFonts.loadFontsFromDir(FONT_DIR) >= 0);
  assert.equal(GlobalFonts.loadFontsFromDir(path.join(FONT_DIR, 'does-not-exist')), 0);
});

test('font property normalizes and ignores invalid values', () => {
  const ctx = createCanvas(10, 10).getContext('2d');
  assert.equal(ctx.font, '10px sans-serif');
  ctx.font = 'bold 20px DejaVu Sans';
  assert.equal(ctx.font, 'bold 20px "DejaVu Sans"');
  ctx.font = 'garbage';
  assert.equal(ctx.font, 'bold 20px "DejaVu Sans"');
  ctx.font = 'italic 12pt serif';
  assert.equal(ctx.font, 'italic 16px serif');
});

test('text state properties validate and survive save/restore', () => {
  const ctx = createCanvas(10, 10).getContext('2d');
  assert.deepEqual([ctx.textAlign, ctx.textBaseline, ctx.direction], ['start', 'alphabetic', 'inherit']);
  ctx.textAlign = 'center';
  ctx.textAlign = 'middle';
  assert.equal(ctx.textAlign, 'center');
  ctx.textBaseline = 'hanging';
  ctx.direction = 'rtl';
  ctx.letterSpacing = '2px';
  ctx.letterSpacing = '2em';
  assert.equal(ctx.letterSpacing, '2px');
  ctx.wordSpacing = '5px';
  ctx.font = '30px DejaVu Sans';
  ctx.save();
  ctx.textAlign = 'right';
  ctx.font = '12px serif';
  ctx.letterSpacing = '0px';
  ctx.restore();
  assert.deepEqual([ctx.textAlign, ctx.font, ctx.letterSpacing, ctx.wordSpacing], ['center', '30px "DejaVu Sans"', '2px', '5px']);
});

test('measureText returns the full metrics object', () => {
  const ctx = createCanvas(10, 10).getContext('2d');
  ctx.font = '100px DejaVu Sans';
  const m = ctx.measureText('Hello');
  assert.ok(m instanceof TextMetrics);
  assert.ok(Math.abs(m.width - 253.5) < 0.6, `width ${m.width}`);
  for (const key of [
    'width', 'actualBoundingBoxLeft', 'actualBoundingBoxRight', 'fontBoundingBoxAscent', 'fontBoundingBoxDescent',
    'actualBoundingBoxAscent', 'actualBoundingBoxDescent', 'emHeightAscent', 'emHeightDescent',
    'hangingBaseline', 'alphabeticBaseline', 'ideographicBaseline',
  ]) {
    assert.equal(typeof m[key], 'number', key);
    assert.ok(Number.isFinite(m[key]), key);
  }
  assert.ok(m.actualBoundingBoxAscent > 60 && m.actualBoundingBoxAscent < 85);
  assert.equal(m.alphabeticBaseline, 0);
  assert.equal(ctx.measureText('').width, 0);
});

test('measured width predicts the drawn extent', () => {
  const canvas = createCanvas(400, 100);
  const ctx = canvas.getContext('2d');
  ctx.font = '48px DejaVu Sans';
  const m = ctx.measureText('Width check');
  ctx.fillText('Width check', 20, 70);
  const [x0, , x1] = inkBox(canvas);
  assert.ok(Math.abs(x0 - (20 - m.actualBoundingBoxLeft)) <= 1);
  assert.ok(Math.abs(x1 + 1 - (20 + m.actualBoundingBoxRight)) <= 1);
});

test('maxWidth squeezes text; zero or negative draws nothing', () => {
  const canvas = createCanvas(300, 60);
  const ctx = canvas.getContext('2d');
  ctx.font = '30px DejaVu Sans';
  ctx.fillText('Squeeze this text', 10, 40, 100);
  const box = inkBox(canvas);
  assert.ok(box[2] - box[0] <= 100);
  const empty = createCanvas(100, 60);
  const e = empty.getContext('2d');
  e.font = '30px DejaVu Sans';
  e.fillText('x', 10, 40, 0);
  e.fillText('x', 10, 40, -1);
  e.fillText('x', 10, 40, NaN);
  assert.equal(inkBox(empty), null);
});

test('unknown families fall back to a registered font', () => {
  const ctx = createCanvas(10, 10).getContext('2d');
  ctx.font = '40px DejaVu Sans';
  const reference = ctx.measureText('Fallback').width;
  ctx.font = '40px "Not Installed", Arial, sans-serif';
  assert.equal(ctx.measureText('Fallback').width, reference);
});

test('missing glyphs and unusual text do not throw', () => {
  const canvas = createCanvas(300, 80);
  const ctx = canvas.getContext('2d');
  ctx.font = '30px DejaVu Sans';
  assert.doesNotThrow(() => {
    ctx.fillText('áéíóú ñ ü ß', 5, 30);
    ctx.fillText('日本語 \u{1F600}', 5, 65);
    ctx.fillText('', 5, 5);
    ctx.fillText('line\nbreak\ttab', 150, 30);
    ctx.fillText(undefined, 5, 5);
    ctx.fillText('x', NaN, 5);
  });
  assert.ok(inkBox(canvas));
});

test('right to left text is shaped and aligned by direction', () => {
  const draw = (align) => {
    const canvas = createCanvas(300, 80);
    const ctx = canvas.getContext('2d');
    ctx.font = '36px DejaVu Sans';
    ctx.direction = 'rtl';
    ctx.textAlign = align;
    ctx.fillText('مرحبا', 150, 55);
    return inkBox(canvas);
  };
  const start = draw('start');
  const left = draw('left');
  const right = draw('right');
  assert.ok(start && start[2] - start[0] > 20);
  assert.ok(start[2] <= 151, 'start with rtl aligns the right edge to x');
  assert.ok(left[0] >= 149);
  assert.ok(right[2] <= 151);
});

test('transforms, styles and compositing apply to text', () => {
  const canvas = createCanvas(200, 100);
  const ctx = canvas.getContext('2d');
  ctx.font = '40px DejaVu Sans';
  ctx.fillStyle = 'rgba(255, 0, 0, 0.5)';
  ctx.globalCompositeOperation = 'source-over';
  ctx.scale(2, 1);
  ctx.fillText('HI', 10, 60);
  const { width, data } = pixelsOf(canvas);
  const box = inkBox(canvas);
  assert.ok(box[0] >= 20 && box[0] < 40);
  const i = ((box[3] * width) + box[0] + 4) * 4;
  assert.equal(data[i], 255);
  assert.equal(data[i + 3], 128);
});

test('text drawing leaves the current path alone', () => {
  const canvas = createCanvas(100, 60);
  const ctx = canvas.getContext('2d');
  ctx.font = '20px DejaVu Sans';
  ctx.beginPath();
  ctx.rect(0, 0, 10, 10);
  ctx.fillText('a', 50, 40);
  ctx.fillStyle = 'red';
  ctx.fill();
  const { data, width } = pixelsOf(canvas);
  assert.deepEqual([...data.subarray(((5 * width) + 5) * 4, ((5 * width) + 5) * 4 + 4)], [255, 0, 0, 255]);
});

test('unsupported text properties fail loudly', () => {
  const ctx = createCanvas(10, 10).getContext('2d');
  assert.throws(() => (ctx.fontKerning = 'none'), code('ERR_NOT_IMPLEMENTED'));
  assert.throws(() => (ctx.fontStretch = 'condensed'), code('ERR_NOT_IMPLEMENTED'));
  assert.throws(() => (ctx.textRendering = 'optimizeSpeed'), code('ERR_NOT_IMPLEMENTED'));
  assert.throws(() => (ctx.textDrawingMode = 'glyph'), /not supported/);
});

test('async encoding of text drawn just before', async () => {
  const canvas = createCanvas(120, 50);
  const ctx = canvas.getContext('2d');
  ctx.font = '30px DejaVu Sans';
  ctx.fillText('Async', 5, 35);
  const [a, b] = await Promise.all([canvas.encode('image/png'), canvas.encode('image/png')]);
  assert.deepEqual(a, b);
  assert.deepEqual(a, canvas.toBuffer());
});

test('deregisterAllFonts removes everything', () => {
  deregisterAllFonts();
  assert.equal(GlobalFonts.families.length, 0);
  const ctx = createCanvas(10, 10).getContext('2d');
  ctx.font = '20px DejaVu Sans';
  assert.throws(() => ctx.fillText('x', 0, 10), code('ERR_NO_FONTS'));
  assert.throws(() => ctx.strokeText('x', 0, 10), code('ERR_NO_FONTS'));
  assert.throws(() => ctx.measureText('x'), code('ERR_NO_FONTS'));
  registerTestFonts();
  assert.doesNotThrow(() => ctx.measureText('x'));
});
