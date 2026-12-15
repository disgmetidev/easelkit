'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const e = require('../packages/easelkit');
const { createCanvas, Path2D, DOMMatrix, DOMPoint, ImageData, CanvasPattern } = e;
const { assertMatchesFixture, pixelAt } = require('./helpers/compare.cjs');
const scenes = require('./helpers/scenes.cjs');

const code = (expected) => (err) => err.code === expected;

test('effects scene matches the reference image', () => {
  const canvas = createCanvas(320, 200);
  scenes.effects(canvas.getContext('2d'), createCanvas, Path2D);
  assertMatchesFixture(assert, canvas, 'effects', { tolerance: 2 });
});

test('DOMMatrix basics and immutability', () => {
  const m = new DOMMatrix();
  assert.ok(m.isIdentity && m.is2D);
  const t = m.translate(10, 20).scale(2);
  assert.deepEqual([t.a, t.b, t.c, t.d, t.e, t.f], [2, 0, 0, 2, 10, 20]);
  assert.ok(m.isIdentity, 'translate returns a new matrix');
  assert.equal(t.m11, 2);
  assert.equal(t.m41, 10);
  assert.equal(t.m33, 1);
  assert.equal(t.m13, 0);
  const self = new DOMMatrix([1, 0, 0, 1, 5, 5]);
  assert.equal(self.translateSelf(1, 1), self);
  assert.equal(self.e, 6);
});

test('DOMMatrix multiply order and point transform', () => {
  const a = new DOMMatrix().translate(10, 0);
  const b = new DOMMatrix().scale(2);
  const ab = a.multiply(b);
  assert.deepEqual(ab.transformPoint({ x: 1, y: 1 }).toJSON(), { x: 12, y: 2, z: 0, w: 1 });
  const ba = b.multiply(a);
  assert.equal(ba.transformPoint(new DOMPoint(1, 1)).x, 22);
  assert.equal(new DOMMatrix().preMultiplySelf(b).multiplySelf(a).e, 20);
});

test('DOMMatrix rotate, skew, flip, inverse', () => {
  const r = new DOMMatrix().rotate(90);
  const p = r.transformPoint({ x: 1, y: 0 });
  assert.ok(Math.abs(p.x) < 1e-12 && Math.abs(p.y - 1) < 1e-12);
  const v = new DOMMatrix().rotateFromVector(0, 1);
  assert.ok(Math.abs(v.b - 1) < 1e-12);
  assert.ok(Math.abs(new DOMMatrix().skewX(45).c - 1) < 1e-12);
  assert.ok(Math.abs(new DOMMatrix().skewY(45).b - 1) < 1e-12);
  assert.equal(new DOMMatrix().flipX().a, -1);
  assert.equal(new DOMMatrix().flipY().d, -1);
  const m = new DOMMatrix([2, 0, 0, 4, 6, 8]);
  assert.ok(m.multiply(m.inverse()).isIdentity);
  const singular = new DOMMatrix([0, 0, 0, 0, 1, 1]).inverse();
  assert.ok(Number.isNaN(singular.a));
  assert.equal(new DOMMatrix().scale(2, 3, 1, 10, 10).e, -10);
});

test('DOMMatrix from strings, arrays and objects', () => {
  assert.equal(new DOMMatrix('translate(5px, 6px)').toString(), 'matrix(1, 0, 0, 1, 5, 6)');
  assert.equal(new DOMMatrix('scale(2) translate(1px)').e, 2);
  assert.equal(new DOMMatrix('matrix(1, 2, 3, 4, 5, 6)').d, 4);
  assert.ok(new DOMMatrix('none').isIdentity && new DOMMatrix('').isIdentity);
  assert.ok(Math.abs(new DOMMatrix('rotate(0.25turn)').b - 1) < 1e-12);
  assert.throws(() => new DOMMatrix('wobble(3)'), code('ERR_INVALID_ARGUMENT'));
  assert.throws(() => new DOMMatrix('translate(5)'), code('ERR_INVALID_ARGUMENT'));
  assert.throws(() => new DOMMatrix([1, 2, 3]), code('ERR_INVALID_ARGUMENT'));
  const flat16 = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 7, 8, 0, 1];
  assert.equal(new DOMMatrix(flat16).f, 8);
  assert.deepEqual([...new DOMMatrix([1, 2, 3, 4, 5, 6]).toFloat64Array()].length, 16);
  assert.equal(DOMMatrix.fromMatrix({ a: 3, f: 9 }).f, 9);
  assert.equal(DOMMatrix.fromMatrix({ m11: 3 }).a, 3);
  assert.throws(() => DOMMatrix.fromMatrix({ a: 1, m11: 2 }), code('ERR_INVALID_ARGUMENT'));
  assert.deepEqual(JSON.parse(JSON.stringify(new DOMMatrix([1, 0, 0, 1, 2, 3]))).m42, 3);
});

test('3D matrix features fail loudly', () => {
  const m = new DOMMatrix();
  assert.throws(() => m.translate(1, 2, 3), code('ERR_NOT_IMPLEMENTED'));
  assert.throws(() => m.scale(1, 1, 2), code('ERR_NOT_IMPLEMENTED'));
  assert.throws(() => m.rotate(10, 20, 30), code('ERR_NOT_IMPLEMENTED'));
  assert.throws(() => m.rotateAxisAngle(1, 0, 0, 10), code('ERR_NOT_IMPLEMENTED'));
  assert.throws(() => (m.m13 = 1), code('ERR_NOT_IMPLEMENTED'));
  assert.throws(() => new DOMMatrix([1, 0, 1, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]), code('ERR_NOT_IMPLEMENTED'));
  assert.doesNotThrow(() => { m.m33 = 1; m.m13 = 0; });
  assert.equal(m.rotateAxisAngle(0, 0, 1, 90).b, 1);
});

test('getTransform and setTransform with matrices', () => {
  const ctx = createCanvas(10, 10).getContext('2d');
  ctx.translate(5, 6);
  ctx.scale(2, 3);
  const m = ctx.getTransform();
  assert.ok(m instanceof DOMMatrix);
  assert.deepEqual([m.a, m.d, m.e, m.f], [2, 3, 5, 6]);
  m.a = 99;
  assert.equal(ctx.getTransform().a, 2, 'the returned matrix is a copy');
  ctx.setTransform(new DOMMatrix([1, 0, 0, 1, 7, 8]));
  assert.equal(ctx.getTransform().e, 7);
  ctx.setTransform({ a: 2, d: 2 });
  assert.deepEqual([ctx.getTransform().a, ctx.getTransform().e], [2, 0]);
  ctx.setTransform(1, 0, 0, 1, 1, 1);
  assert.equal(ctx.getTransform().e, 1);
  ctx.setTransform();
  assert.ok(ctx.getTransform().isIdentity);
  assert.throws(() => ctx.setTransform(null), code('ERR_INVALID_ARGUMENT'));
});

test('Path2D drawing, copy and addPath', () => {
  const canvas = createCanvas(60, 40);
  const ctx = canvas.getContext('2d');
  const a = new Path2D();
  a.rect(0, 0, 10, 10);
  const b = new Path2D(a);
  b.addPath(a, new DOMMatrix().translate(20, 0));
  ctx.fillStyle = 'red';
  ctx.translate(5, 5);
  ctx.fill(b);
  assert.deepEqual(pixelAt(canvas, 10, 10), [255, 0, 0, 255]);
  assert.deepEqual(pixelAt(canvas, 30, 10), [255, 0, 0, 255]);
  assert.equal(pixelAt(canvas, 22, 10)[3], 0);
  a.rect(100, 100, 5, 5);
  assert.equal(b.addPath(b), undefined);
  assert.throws(() => b.addPath({}), code('ERR_INVALID_ARGUMENT'));
  assert.throws(() => new Path2D(5), code('ERR_INVALID_ARGUMENT'));
});

test('Path2D from SVG data, including relative commands, arcs and bad input', () => {
  const canvas = createCanvas(40, 40);
  const ctx = canvas.getContext('2d');
  const p = new Path2D('m 5 5 h 20 v 20 h -20 z');
  assert.equal(ctx.isPointInPath(p, 10, 10), true);
  assert.equal(ctx.isPointInPath(p, 30, 10), false);
  const arc = new Path2D('M 5 20 A 15 15 0 0 0 35 20 Z');
  assert.equal(ctx.isPointInPath(arc, 20, 30), true);
  assert.equal(ctx.isPointInPath(arc, 20, 10), false);
  assert.doesNotThrow(() => new Path2D('M 1 2 nonsense'));
  assert.doesNotThrow(() => new Path2D(''));
  const partial = new Path2D('M 0 0 L 10 0 L 10 10 oops');
  assert.equal(ctx.isPointInPath(partial, 8, 2), true);
});

test('Path2D methods validate like the context', () => {
  const p = new Path2D();
  assert.throws(() => p.arc(0, 0, -1, 0, 1), code('ERR_INDEX_SIZE'));
  assert.throws(() => p.ellipse(0, 0, -1, 1, 0, 0, 1), code('ERR_INDEX_SIZE'));
  assert.throws(() => p.roundRect(0, 0, 10, 10, -3), code('ERR_INDEX_SIZE'));
  assert.throws(() => p.roundRect(0, 0, 10, 10, [1, 2, 3, 4, 5]), code('ERR_INVALID_ARGUMENT'));
  assert.doesNotThrow(() => {
    p.moveTo(NaN, 0);
    p.lineTo(Infinity, 1);
    p.rect(NaN, 0, 1, 1);
    p.arcTo(0, 0, 10, 0, 5);
    p.roundRect(0, 0, 10, 10, [2, 4]);
    p.quadraticCurveTo(1, 1, 2, 2);
    p.bezierCurveTo(1, 1, 2, 2, 3, 3);
  });
});

test('stroke and clip accept Path2D; wrong argument types throw', () => {
  const canvas = createCanvas(40, 40);
  const ctx = canvas.getContext('2d');
  const line = new Path2D();
  line.moveTo(5, 20);
  line.lineTo(35, 20);
  ctx.lineWidth = 6;
  ctx.strokeStyle = 'blue';
  ctx.stroke(line);
  assert.deepEqual(pixelAt(canvas, 20, 20), [0, 0, 255, 255]);
  const box = new Path2D();
  box.rect(0, 0, 10, 10);
  ctx.save();
  ctx.clip(box);
  ctx.fillStyle = 'red';
  ctx.fillRect(0, 0, 40, 40);
  ctx.restore();
  assert.deepEqual(pixelAt(canvas, 5, 5), [255, 0, 0, 255]);
  assert.deepEqual(pixelAt(canvas, 20, 20), [0, 0, 255, 255]);
  assert.throws(() => ctx.stroke('x'), code('ERR_INVALID_ARGUMENT'));
  assert.throws(() => ctx.fill(box, 'sideways'), code('ERR_INVALID_ARGUMENT'));
});

test('isPointInPath and isPointInStroke on the current path', () => {
  const ctx = createCanvas(60, 60).getContext('2d');
  ctx.beginPath();
  ctx.rect(10, 10, 30, 30);
  ctx.rect(20, 20, 10, 10);
  assert.equal(ctx.isPointInPath(25, 25), true);
  assert.equal(ctx.isPointInPath(25, 25, 'evenodd'), false);
  assert.equal(ctx.isPointInPath(5, 5), false);
  assert.equal(ctx.isPointInPath(NaN, 5), false);
  ctx.lineWidth = 6;
  assert.equal(ctx.isPointInStroke(10, 25), true);
  assert.equal(ctx.isPointInStroke(12.5, 25), true);
  assert.equal(ctx.isPointInStroke(15, 15), false);
  assert.throws(() => ctx.isPointInPath(1, 1, 'x'), code('ERR_INVALID_ARGUMENT'));
});

test('createPattern with images, canvases and bad input', async () => {
  const tile = createCanvas(2, 2);
  const t = tile.getContext('2d');
  t.fillStyle = 'red';
  t.fillRect(0, 0, 1, 2);
  t.fillStyle = 'blue';
  t.fillRect(1, 0, 1, 2);
  const ctx = createCanvas(8, 4).getContext('2d');
  ctx.imageSmoothingEnabled = false;
  const pattern = ctx.createPattern(tile, 'repeat');
  assert.ok(pattern instanceof CanvasPattern);
  ctx.fillStyle = pattern;
  assert.equal(ctx.fillStyle, pattern);
  ctx.fillRect(0, 0, 8, 4);
  const img = await e.loadImage(tile.toBuffer());
  const fromImage = ctx.createPattern(img, null);
  assert.ok(fromImage instanceof CanvasPattern);
  assert.ok(ctx.createPattern(tile, ''));
  assert.throws(() => ctx.createPattern(tile, 'tile'), code('ERR_INVALID_ARGUMENT'));
  assert.throws(() => ctx.createPattern({}, 'repeat'), code('ERR_INVALID_ARGUMENT'));
  assert.throws(() => ctx.createPattern(new e.Image(), 'repeat'), code('ERR_IMAGE_NOT_LOADED'));
  assert.throws(() => ctx.createPattern(createCanvas(0, 0), 'repeat'), code('ERR_INVALID_ARGUMENT'));
  assert.throws(() => pattern.setTransform(5), code('ERR_INVALID_ARGUMENT'));
  pattern.setTransform(new DOMMatrix().scale(2));
});

test('a pattern is a snapshot of its source canvas and keeps its transform live', () => {
  const src = createCanvas(2, 2);
  const s = src.getContext('2d');
  s.fillStyle = 'red';
  s.fillRect(0, 0, 2, 2);
  const canvas = createCanvas(8, 8);
  const ctx = canvas.getContext('2d');
  const pattern = ctx.createPattern(src, 'repeat');
  s.fillStyle = 'blue';
  s.fillRect(0, 0, 2, 2);
  ctx.fillStyle = pattern;
  pattern.setTransform({ a: 2, d: 2, e: 0, f: 0 });
  ctx.fillRect(0, 0, 8, 8);
  assert.deepEqual(pixelAt(canvas, 3, 3), [255, 0, 0, 255]);
});

test('pattern style survives save and restore', () => {
  const src = createCanvas(2, 2);
  const ctx = createCanvas(4, 4).getContext('2d');
  const pattern = ctx.createPattern(src, 'repeat');
  ctx.fillStyle = pattern;
  ctx.save();
  ctx.fillStyle = 'red';
  ctx.restore();
  assert.equal(ctx.fillStyle, pattern);
});

test('ImageData construction and validation', () => {
  const a = new ImageData(3, 2);
  assert.deepEqual([a.width, a.height, a.data.length, a.colorSpace], [3, 2, 24, 'srgb']);
  assert.ok(a.data instanceof Uint8ClampedArray);
  const b = new ImageData(new Uint8ClampedArray(16), 2);
  assert.deepEqual([b.width, b.height], [2, 2]);
  assert.equal(new ImageData(new Uint8ClampedArray(16), 2, 2).height, 2);
  assert.throws(() => new ImageData(0, 5), code('ERR_INDEX_SIZE'));
  assert.throws(() => new ImageData(5, 0), code('ERR_INDEX_SIZE'));
  assert.throws(() => new ImageData(-1, 5), code('ERR_INDEX_SIZE'));
  assert.throws(() => new ImageData(NaN, 5), code('ERR_INVALID_ARGUMENT'));
  assert.throws(() => new ImageData(100000, 100000), code('ERR_INDEX_SIZE'));
  assert.throws(() => new ImageData(new Uint8ClampedArray(15), 1), code('ERR_INDEX_SIZE'));
  assert.throws(() => new ImageData(new Uint8ClampedArray(16), 3), code('ERR_INDEX_SIZE'));
  assert.throws(() => new ImageData(new Uint8ClampedArray(16), 2, 3), code('ERR_INDEX_SIZE'));
  assert.throws(() => new ImageData(new Uint8ClampedArray(0), 1), code('ERR_INDEX_SIZE'));
  assert.throws(() => new ImageData(new Uint8Array(16), 2), code('ERR_INVALID_ARGUMENT'));
  assert.throws(() => new ImageData(1, 1, { colorSpace: 'display-p3' }), code('ERR_NOT_IMPLEMENTED'));
  assert.doesNotThrow(() => new ImageData(1, 1, { colorSpace: 'srgb' }));
});

test('getImageData, putImageData and createImageData', () => {
  const canvas = createCanvas(4, 4);
  const ctx = canvas.getContext('2d');
  ctx.fillStyle = 'rgb(10, 20, 30)';
  ctx.fillRect(1, 1, 2, 2);
  const data = ctx.getImageData(0, 0, 4, 4);
  assert.deepEqual([data.width, data.height], [4, 4]);
  assert.deepEqual([...data.data.slice(0, 4)], [0, 0, 0, 0]);
  assert.deepEqual([...data.data.slice((1 * 4 + 1) * 4, (1 * 4 + 1) * 4 + 4)], [10, 20, 30, 255]);

  const copy = createCanvas(4, 4).getContext('2d');
  copy.putImageData(data, 0, 0);
  assert.deepEqual(copy.getImageData(0, 0, 4, 4).data, data.data);

  const blank = ctx.createImageData(2, 3);
  assert.deepEqual([blank.width, blank.height, blank.data.length], [2, 3, 24]);
  assert.deepEqual([ctx.createImageData(data).width, ctx.createImageData(data).height], [4, 4]);
  assert.ok(blank.data.every((v) => v === 0));
});

test('putImageData ignores transform, clip, alpha and composite; honours dirty rectangle', () => {
  const canvas = createCanvas(8, 8);
  const ctx = canvas.getContext('2d');
  const img = new ImageData(new Uint8ClampedArray([255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 0, 255]), 2, 2);
  ctx.rect(0, 0, 1, 1);
  ctx.clip();
  ctx.globalAlpha = 0.1;
  ctx.globalCompositeOperation = 'destination-out';
  ctx.scale(4, 4);
  ctx.putImageData(img, 3, 3);
  assert.deepEqual(pixelAt(canvas, 3, 3), [255, 0, 0, 255]);
  assert.deepEqual(pixelAt(canvas, 4, 4), [255, 255, 0, 255]);
  const d = createCanvas(8, 8);
  d.getContext('2d').putImageData(img, 2, 2, 1, 0, 1, 1);
  assert.deepEqual(pixelAt(d, 3, 2), [0, 255, 0, 255]);
  assert.equal(pixelAt(d, 2, 2)[3], 0);
});

test('getImageData validation and out-of-canvas reads', () => {
  const ctx = createCanvas(4, 4).getContext('2d');
  assert.throws(() => ctx.getImageData(0, 0, 0, 1), code('ERR_INDEX_SIZE'));
  assert.throws(() => ctx.getImageData(0, 0, 1, 0), code('ERR_INDEX_SIZE'));
  assert.throws(() => ctx.getImageData(NaN, 0, 1, 1), code('ERR_INVALID_ARGUMENT'));
  assert.throws(() => ctx.getImageData(0, 0, Infinity, 1), code('ERR_INVALID_ARGUMENT'));
  assert.throws(() => ctx.getImageData(0, 0, 1e6, 1e6), code('ERR_INDEX_SIZE'));
  assert.throws(() => ctx.getImageData(0, 0, 1, 1, { colorSpace: 'display-p3' }), code('ERR_NOT_IMPLEMENTED'));
  assert.ok(ctx.getImageData(-100, -100, 2, 2).data.every((v) => v === 0));
  assert.equal(ctx.getImageData(0, 0, -2, -2).width, 2);
  assert.throws(() => ctx.putImageData({}, 0, 0), code('ERR_INVALID_ARGUMENT'));
  assert.throws(() => ctx.putImageData(new ImageData(1, 1), NaN, 0), code('ERR_INVALID_ARGUMENT'));
});

test('getImageData on a resized canvas and after dispose', () => {
  const canvas = createCanvas(4, 4);
  const ctx = canvas.getContext('2d');
  canvas.width = 2;
  assert.equal(ctx.getImageData(0, 0, 4, 4).data.length, 64);
  canvas.dispose();
  assert.throws(() => ctx.getImageData(0, 0, 1, 1), code('ERR_CANVAS_DISPOSED'));
});

test('shadow properties validate and are part of the state', () => {
  const ctx = createCanvas(4, 4).getContext('2d');
  assert.deepEqual([ctx.shadowColor, ctx.shadowBlur, ctx.shadowOffsetX, ctx.shadowOffsetY], ['rgba(0, 0, 0, 0)', 0, 0, 0]);
  ctx.shadowColor = 'red';
  ctx.shadowColor = 'nonsense';
  assert.equal(ctx.shadowColor, '#ff0000');
  ctx.shadowBlur = -1;
  ctx.shadowBlur = NaN;
  assert.equal(ctx.shadowBlur, 0);
  ctx.shadowBlur = 5;
  ctx.shadowOffsetX = Infinity;
  ctx.shadowOffsetY = 3;
  assert.deepEqual([ctx.shadowBlur, ctx.shadowOffsetX, ctx.shadowOffsetY], [5, 0, 3]);
  ctx.save();
  ctx.shadowBlur = 20;
  ctx.restore();
  assert.equal(ctx.shadowBlur, 5);
});

test('shadows draw below fills, strokes, images and text', async () => {
  const canvas = createCanvas(60, 60);
  const ctx = canvas.getContext('2d');
  ctx.shadowColor = 'blue';
  ctx.shadowOffsetY = 30;
  ctx.fillStyle = 'red';
  ctx.fillRect(5, 5, 10, 10);
  assert.deepEqual(pixelAt(canvas, 10, 10), [255, 0, 0, 255]);
  assert.deepEqual(pixelAt(canvas, 10, 40), [0, 0, 255, 255]);
  const img = await e.loadImage(canvas.toBuffer());
  const other = createCanvas(60, 60);
  const octx = other.getContext('2d');
  octx.shadowColor = 'green';
  octx.shadowOffsetX = 30;
  octx.drawImage(img, 0, 0, 20, 20);
  const shadow = pixelAt(other, 33, 3);
  assert.ok(shadow[3] > 200 && shadow[1] > 100 && shadow[0] < 10, `shadow of the scaled image: ${shadow}`);
  assert.equal(pixelAt(other, 12, 12)[3], 0);
});

test('filter property parsing and application', () => {
  const canvas = createCanvas(8, 8);
  const ctx = canvas.getContext('2d');
  assert.equal(ctx.filter, 'none');
  ctx.filter = 'invert(100%)';
  assert.equal(ctx.filter, 'invert(100%)');
  ctx.fillStyle = 'rgb(255, 0, 0)';
  ctx.fillRect(0, 0, 8, 8);
  assert.deepEqual(pixelAt(canvas, 4, 4), [0, 255, 255, 255]);
  ctx.filter = 'garbage(1)';
  assert.equal(ctx.filter, 'invert(100%)');
  assert.throws(() => (ctx.filter = 'url(#blur)'), code('ERR_NOT_IMPLEMENTED'));
  ctx.filter = 'none';
  assert.equal(ctx.filter, 'none');
  ctx.save();
  ctx.filter = 'blur(2px)';
  ctx.restore();
  assert.equal(ctx.filter, 'none');
});

test('every filter function runs', () => {
  for (const f of ['blur(1px)', 'brightness(1.5)', 'contrast(50%)', 'grayscale(1)', 'sepia(1)', 'saturate(2)', 'hue-rotate(90deg)', 'invert(1)', 'opacity(0.5)', 'drop-shadow(2px 2px 2px black)', 'blur(1px) sepia(0.5) contrast(120%)']) {
    const canvas = createCanvas(30, 30);
    const ctx = canvas.getContext('2d');
    ctx.filter = f;
    assert.equal(ctx.filter, f);
    ctx.fillStyle = '#336699';
    ctx.fillRect(5, 5, 20, 20);
    assert.ok(pixelAt(canvas, 15, 15)[3] > 0, f);
  }
});

test('unsupported node-canvas and Web properties still fail loudly', () => {
  const ctx = createCanvas(4, 4).getContext('2d');
  for (const name of ['fontKerning', 'fontStretch', 'fontVariantCaps', 'textRendering', 'antialias', 'patternQuality', 'quality', 'textDrawingMode']) {
    assert.throws(() => { ctx[name] = 'x'; }, code('ERR_NOT_IMPLEMENTED'), name);
    assert.equal(typeof ctx[name], 'string');
  }
});

test('effects and patterns under concurrent encodes', async () => {
  const canvas = createCanvas(80, 80);
  const ctx = canvas.getContext('2d');
  ctx.shadowColor = 'black';
  ctx.shadowBlur = 6;
  ctx.shadowOffsetX = 3;
  ctx.filter = 'saturate(1.5)';
  ctx.fillStyle = 'orange';
  ctx.fillRect(10, 10, 40, 40);
  const results = await Promise.all(Array.from({ length: 8 }, () => canvas.encode('image/png')));
  for (const r of results) assert.deepEqual(r, results[0]);
});
