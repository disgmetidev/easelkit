'use strict';

// node bench/run.cjs [--compare]   Times common operations. --compare also runs any of
// "canvas" or "@napi-rs/canvas" that happen to be installed; neither is a dependency here.
const path = require('node:path');
const { performance } = require('node:perf_hooks');
const easelkit = require('../packages/easelkit');
const { FONT_DIR } = require('../test/helpers/fonts.cjs');

easelkit.GlobalFonts.registerFromPath(path.join(FONT_DIR, 'DejaVuSans.ttf'));

const libs = [{ name: 'easelkit', lib: easelkit, font: 'DejaVu Sans' }];
if (process.argv.includes('--compare')) {
  for (const name of ['canvas', '@napi-rs/canvas']) {
    try {
      const lib = require(name);
      if (name === '@napi-rs/canvas') lib.GlobalFonts.registerFromPath(path.join(FONT_DIR, 'DejaVuSans.ttf'), 'DejaVu Sans');
      else lib.registerFont(path.join(FONT_DIR, 'DejaVuSans.ttf'), { family: 'DejaVu Sans' });
      libs.push({ name, lib, font: 'DejaVu Sans' });
    } catch {
      console.log(`(${name} is not installed, skipped)`);
    }
  }
}

const cases = {
  'fillRect x 1000 (800x600)': ({ lib }) => {
    const ctx = lib.createCanvas(800, 600).getContext('2d');
    for (let i = 0; i < 1000; i++) {
      ctx.fillStyle = `rgb(${i % 256}, 80, 120)`;
      ctx.fillRect((i * 7) % 700, (i * 13) % 500, 100, 80);
    }
    return ctx;
  },
  'stroked paths x 500': ({ lib }) => {
    const ctx = lib.createCanvas(800, 600).getContext('2d');
    ctx.lineWidth = 3;
    for (let i = 0; i < 500; i++) {
      ctx.beginPath();
      ctx.moveTo(i % 800, 10);
      ctx.bezierCurveTo(100, (i * 3) % 600, 500, 20, (i * 5) % 800, 590);
      ctx.stroke();
    }
    return ctx;
  },
  'linear gradient fill (1920x1080)': ({ lib }) => {
    const ctx = lib.createCanvas(1920, 1080).getContext('2d');
    const g = ctx.createLinearGradient(0, 0, 1920, 1080);
    g.addColorStop(0, '#f72585');
    g.addColorStop(1, '#4cc9f0');
    ctx.fillStyle = g;
    ctx.fillRect(0, 0, 1920, 1080);
    return ctx;
  },
  'fillText x 200': ({ lib, font }) => {
    const ctx = lib.createCanvas(800, 600).getContext('2d');
    ctx.font = `24px ${font}`;
    for (let i = 0; i < 200; i++) ctx.fillText('The quick brown fox jumps over the lazy dog', 10, 20 + (i % 28) * 20);
    return ctx;
  },
  'drawImage scaled x 200': ({ lib }) => {
    const src = lib.createCanvas(256, 256);
    src.getContext('2d').fillRect(0, 0, 256, 256);
    const ctx = lib.createCanvas(800, 600).getContext('2d');
    for (let i = 0; i < 200; i++) ctx.drawImage(src, (i * 11) % 700, (i * 17) % 500, 120, 90);
    return ctx;
  },
  'shadowBlur 12, 50 shapes': ({ lib }) => {
    const ctx = lib.createCanvas(800, 600).getContext('2d');
    ctx.shadowColor = 'rgba(0,0,0,0.5)';
    ctx.shadowBlur = 12;
    for (let i = 0; i < 50; i++) ctx.fillRect((i * 31) % 700, (i * 19) % 500, 60, 60);
    return ctx;
  },
  'PNG encode (1920x1080 gradient)': ({ lib, cache }) => {
    if (!cache.big) {
      const c = lib.createCanvas(1920, 1080);
      const ctx = c.getContext('2d');
      const g = ctx.createLinearGradient(0, 0, 1920, 1080);
      g.addColorStop(0, '#f72585');
      g.addColorStop(1, '#4cc9f0');
      ctx.fillStyle = g;
      ctx.fillRect(0, 0, 1920, 1080);
      cache.big = c;
    }
    cache.big.toBuffer('image/png');
  },
  'JPEG encode (1920x1080 gradient)': ({ cache }) => {
    cache.big.toBuffer('image/jpeg');
  },
};

// Some libraries record drawing and rasterize later, so each run ends by reading a pixel.
function run(fn, ctx) {
  const target = fn(ctx);
  if (target) target.getImageData(0, 0, 1, 1);
}

function time(fn, ctx) {
  run(fn, ctx);
  const samples = [];
  const deadline = performance.now() + 1500;
  while (samples.length < 5 || (performance.now() < deadline && samples.length < 200)) {
    const start = performance.now();
    run(fn, ctx);
    samples.push(performance.now() - start);
  }
  samples.sort((a, b) => a - b);
  return samples[samples.length >> 1];
}

const rows = [];
for (const [name, fn] of Object.entries(cases)) {
  const row = { case: name };
  for (const entry of libs) row[entry.name] = time(fn, { ...entry, cache: entry.cache ?? (entry.cache = {}) }).toFixed(2);
  rows.push(row);
}
console.log(`node ${process.version} ${process.platform}-${process.arch}; median ms per run`);
console.table(rows);
