// Setup and drawing helpers shared by the gallery files in this folder. It loads easelkit-web in
// Node, registers DejaVu Sans and writes the images to docs/images.
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import { createRequire } from 'node:module';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const require = createRequire(import.meta.url);
globalThis.EASELKIT_WASM = fs.readFileSync(require.resolve('easelkit-web/easelkit_wasm_bg.wasm'));
const easelkit = await import('easelkit-web');

export const { createCanvas, loadImage, GlobalFonts } = easelkit;

const root = path.join(path.dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const images = path.join(root, 'docs', 'images');
for (const file of ['DejaVuSans.ttf', 'DejaVuSans-Bold.ttf']) {
  GlobalFonts.register(fs.readFileSync(path.join(root, 'test', 'fixtures', 'fonts', file)));
}
export const avatar = await loadImage(fs.readFileSync(path.join(images, 'avatar.png')));

export async function save(name, canvas) {
  fs.writeFileSync(path.join(images, `web-${name}.png`), await canvas.encode('image/png'));
  console.log(`web-${name}.png ${canvas.width}x${canvas.height}`);
}

/** Draws one frame per step and joins them with ffmpeg, which must be on PATH. */
export async function saveGif(name, draw, { fps, seconds }) {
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
  console.log(`web-${name}.gif`);
}

export // Drawing code for the easelkit-web gallery. It only needs `createCanvas` and Canvas 2D calls,
// so the same functions run in a page and in Node. All names and numbers are sample values.
const FONT = '"DejaVu Sans"';

export const TAU = Math.PI * 2;

export const USER = 'disgmetidev';

export const C = {
  bg: '#111214',
  panel: '#191a1e',
  line: '#2e3036',
  text: '#e2e2e2',
  muted: '#85878e',
  gold: '#b8964a',
  silver: '#8d929b',
  bronze: '#8a6242',
  green: '#6f9a68',
  red: '#a8605a',
  blue: '#64809c',
};

export function page(createCanvas, width, height, color = C.bg) {
  const canvas = createCanvas(width, height);
  const ctx = canvas.getContext('2d');
  ctx.fillStyle = color;
  ctx.fillRect(0, 0, width, height);
  return { canvas, ctx };
}

export function rect(ctx, x, y, w, h, color) {
  ctx.fillStyle = color;
  ctx.fillRect(x, y, w, h);
}

export function panel(ctx, x, y, w, h, border = C.line, fill = C.panel) {
  ctx.beginPath();
  ctx.roundRect(x, y, w, h, 6);
  ctx.fillStyle = fill;
  ctx.fill();
  ctx.strokeStyle = border;
  ctx.lineWidth = 2;
  ctx.stroke();
}

export function text(ctx, value, x, y, size, color = C.text, { bold = false, align = 'left', max } = {}) {
  let s = size;
  const font = () => `${bold ? 'bold ' : ''}${s}px ${FONT}`;
  ctx.font = font();
  while (max && s > 8 && ctx.measureText(value).width > max) {
    s -= 1;
    ctx.font = font();
  }
  ctx.fillStyle = color;
  ctx.textAlign = align;
  ctx.textBaseline = 'alphabetic';
  ctx.fillText(value, x, y);
}

export // Line icons on a 24 by 24 grid.
const ICONS = {
  users: (c) => {
    c.arc(9, 8, 3.5, 0, TAU);
    c.moveTo(3, 20);
    c.arc(9, 20, 6, Math.PI, TAU);
    c.moveTo(19, 8.5);
    c.arc(16.5, 8.5, 2.5, 0, TAU);
    c.moveTo(16.5, 14);
    c.arc(16.5, 19, 5, -Math.PI / 2, 0);
  },
  gauge: (c) => {
    c.arc(12, 15, 9, Math.PI, TAU);
    c.moveTo(12, 15);
    c.lineTo(17, 10);
    c.moveTo(3, 19);
    c.lineTo(21, 19);
  },
  signal: (c) => {
    for (const [x, y] of [[5, 16], [12, 11], [19, 5]]) {
      c.moveTo(x, 20);
      c.lineTo(x, y);
    }
  },
  clock: (c) => {
    c.arc(12, 12, 9, 0, TAU);
    c.moveTo(12, 7);
    c.lineTo(12, 12);
    c.lineTo(16, 14);
  },
  crown: (c) => {
    c.moveTo(4, 18);
    c.lineTo(3, 7);
    c.lineTo(8.5, 11);
    c.lineTo(12, 5);
    c.lineTo(15.5, 11);
    c.lineTo(21, 7);
    c.lineTo(20, 18);
    c.closePath();
  },
  shield: (c) => {
    c.moveTo(12, 3);
    c.lineTo(20, 6);
    c.quadraticCurveTo(20, 17, 12, 21);
    c.quadraticCurveTo(4, 17, 4, 6);
    c.closePath();
  },
  hammer: (c) => {
    c.rect(7, 4, 12, 6);
    c.moveTo(12, 10);
    c.lineTo(8, 21);
  },
  heart: (c) => {
    c.moveTo(12, 20);
    c.bezierCurveTo(1, 13, 4, 4, 12, 8);
    c.bezierCurveTo(20, 4, 23, 13, 12, 20);
  },
  crosshair: (c) => {
    c.arc(12, 12, 7, 0, TAU);
    for (const [x0, y0, x1, y1] of [[12, 1, 12, 8], [12, 16, 12, 23], [1, 12, 8, 12], [16, 12, 23, 12]]) {
      c.moveTo(x0, y0);
      c.lineTo(x1, y1);
    }
  },
  swords: (c) => {
    c.moveTo(4, 4);
    c.lineTo(18, 18);
    c.moveTo(20, 4);
    c.lineTo(6, 18);
    c.moveTo(15, 21);
    c.lineTo(21, 15);
    c.moveTo(3, 15);
    c.lineTo(9, 21);
  },
  burst: (c) => {
    for (let i = 0; i < 8; i++) {
      const a = (i * TAU) / 8;
      c.moveTo(12 + 5 * Math.cos(a), 12 + 5 * Math.sin(a));
      c.lineTo(12 + 10 * Math.cos(a), 12 + 10 * Math.sin(a));
    }
  },
  head: (c) => {
    c.arc(12, 9, 6, 0, TAU);
    c.moveTo(4, 22);
    c.quadraticCurveTo(12, 12, 20, 22);
  },
  trophy: (c) => {
    c.moveTo(7, 4);
    c.lineTo(17, 4);
    c.lineTo(17, 9);
    c.arc(12, 9, 5, 0, Math.PI);
    c.closePath();
    c.moveTo(7, 6);
    c.quadraticCurveTo(2, 6, 7, 12);
    c.moveTo(17, 6);
    c.quadraticCurveTo(22, 6, 17, 12);
    c.moveTo(12, 14);
    c.lineTo(12, 19);
    c.moveTo(8, 20);
    c.lineTo(16, 20);
  },
  cross: (c) => {
    c.moveTo(6, 6);
    c.lineTo(18, 18);
    c.moveTo(18, 6);
    c.lineTo(6, 18);
  },
  equals: (c) => {
    c.moveTo(5, 9);
    c.lineTo(19, 9);
    c.moveTo(5, 15);
    c.lineTo(19, 15);
  },
  chat: (c) => {
    c.roundRect(3, 4, 18, 13, 3);
    c.moveTo(8, 17);
    c.lineTo(7, 21);
    c.lineTo(13, 17);
  },
  diamond: (c) => {
    c.moveTo(7, 4);
    c.lineTo(17, 4);
    c.lineTo(22, 10);
    c.lineTo(12, 21);
    c.lineTo(2, 10);
    c.closePath();
    c.moveTo(2, 10);
    c.lineTo(22, 10);
  },
  box: (c) => {
    c.moveTo(12, 3);
    c.lineTo(20, 7);
    c.lineTo(20, 17);
    c.lineTo(12, 21);
    c.lineTo(4, 17);
    c.lineTo(4, 7);
    c.closePath();
    c.moveTo(4, 7);
    c.lineTo(12, 11);
    c.lineTo(20, 7);
    c.moveTo(12, 11);
    c.lineTo(12, 21);
  },
};

export /** Draws an icon with its top left corner at (x, y). */
function icon(ctx, name, x, y, size, color) {
  ctx.save();
  ctx.translate(x, y);
  ctx.scale(size / 24, size / 24);
  ctx.beginPath();
  ICONS[name](ctx);
  ctx.strokeStyle = color;
  ctx.lineWidth = 2;
  ctx.lineCap = 'round';
  ctx.lineJoin = 'round';
  ctx.stroke();
  ctx.restore();
}

export /** The easelkit mark: a board on an easel. */
function logo(ctx, x, y, size, color) {
  ctx.save();
  ctx.translate(x, y);
  ctx.scale(size / 24, size / 24);
  rect(ctx, 3, 3, 18, 12, color);
  rect(ctx, 6, 6, 5, 6, '#c2694f');
  rect(ctx, 13, 6, 5, 3, '#6d93a8');
  ctx.beginPath();
  ctx.moveTo(8, 15);
  ctx.lineTo(4, 23);
  ctx.moveTo(16, 15);
  ctx.lineTo(20, 23);
  ctx.moveTo(12, 0);
  ctx.lineTo(12, 3);
  ctx.moveTo(12, 15);
  ctx.lineTo(12, 20);
  ctx.strokeStyle = color;
  ctx.lineWidth = 2;
  ctx.lineCap = 'round';
  ctx.stroke();
  ctx.restore();
}
