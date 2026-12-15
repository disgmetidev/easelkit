'use strict';

const fs = require('node:fs');
const path = require('node:path');
const { encodePng, decodePng } = require('./png.cjs');

const FIXTURES = path.join(__dirname, '..', 'fixtures', 'ref');
const OUTPUT = path.join(__dirname, '..', 'output');

function pixelsOf(canvas) {
  return decodePng(canvas.toBuffer('image/png'));
}

/**
 * Compares two RGBA images. A pixel differs when any channel is off by more than
 * `tolerance`; the comparison fails when more than `maxDiffPixels` pixels differ.
 */
function diffImages(a, b, { tolerance = 0, maxDiffPixels = 0 } = {}) {
  if (a.width !== b.width || a.height !== b.height) {
    return { ok: false, reason: `size ${a.width}x${a.height} != ${b.width}x${b.height}` };
  }
  const diff = new Uint8Array(a.data.length);
  let count = 0;
  let maxDelta = 0;
  for (let i = 0; i < a.data.length; i += 4) {
    let worst = 0;
    for (let k = 0; k < 4; k++) worst = Math.max(worst, Math.abs(a.data[i + k] - b.data[i + k]));
    maxDelta = Math.max(maxDelta, worst);
    if (worst > tolerance) {
      count++;
      diff.set([255, 0, 0, 255], i);
    } else {
      const gray = (a.data[i] + a.data[i + 1] + a.data[i + 2]) / 3 >> 1;
      diff.set([gray, gray, gray, 255], i);
    }
  }
  return { ok: count <= maxDiffPixels, count, maxDelta, diff };
}

function assertMatchesFixture(assert, canvas, name, options = {}) {
  const actual = pixelsOf(canvas);
  const file = path.join(FIXTURES, `${name}.png`);
  if (process.env.UPDATE_FIXTURES === '1') {
    fs.mkdirSync(FIXTURES, { recursive: true });
    fs.writeFileSync(file, encodePng(actual.width, actual.height, actual.data));
    return;
  }
  assert.ok(fs.existsSync(file), `missing fixture ${name}.png (run with UPDATE_FIXTURES=1 to create it)`);
  const expected = decodePng(fs.readFileSync(file));
  const result = diffImages(actual, expected, options);
  if (!result.ok) {
    fs.mkdirSync(OUTPUT, { recursive: true });
    fs.writeFileSync(path.join(OUTPUT, `${name}.actual.png`), encodePng(actual.width, actual.height, actual.data));
    if (result.diff) fs.writeFileSync(path.join(OUTPUT, `${name}.diff.png`), encodePng(actual.width, actual.height, result.diff));
    assert.fail(
      `${name}: ${result.reason ?? `${result.count} pixels differ (max channel delta ${result.maxDelta}, tolerance ${options.tolerance ?? 0})`}; ` +
        `wrote test/output/${name}.actual.png and ${name}.diff.png`,
    );
  }
}

function pixelAt(canvas, x, y) {
  const { width, data } = pixelsOf(canvas);
  const i = (y * width + x) * 4;
  return [data[i], data[i + 1], data[i + 2], data[i + 3]];
}

module.exports = { assertMatchesFixture, diffImages, pixelsOf, pixelAt };
