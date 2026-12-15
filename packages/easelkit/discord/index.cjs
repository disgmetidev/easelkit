'use strict';

const { createCanvas, loadImage, Image } = require('../index.cjs');

function invalid(message) {
  const err = new TypeError(message);
  err.code = 'ERR_INVALID_ARGUMENT';
  return err;
}

function finite(value, name) {
  if (typeof value !== 'number' || !Number.isFinite(value)) throw invalid(`${name} must be a finite number`);
  return value;
}

/**
 * Loads an avatar from a URL, Buffer, Image, or an object with displayAvatarURL()
 * (such as a discord.js User or GuildMember). If loading fails and `fallback` is given,
 * the fallback is loaded instead.
 */
async function loadAvatar(source, options = {}) {
  const { size = 128, extension = 'png', fallback } = options;
  const resolve = (value) => {
    if (value instanceof Image) return value;
    if (value && typeof value.displayAvatarURL === 'function') return value.displayAvatarURL({ extension, size, forceStatic: true });
    if (value && typeof value.avatarURL === 'function') {
      const url = value.avatarURL({ extension, size, forceStatic: true });
      if (url) return url;
    }
    return value;
  };
  try {
    const target = resolve(source);
    return target instanceof Image ? target : await loadImage(target, options.request);
  } catch (err) {
    if (fallback === undefined) throw err;
    const target = resolve(fallback);
    return target instanceof Image ? target : loadImage(target);
  }
}

/** Adds a rounded rectangle to the current path, then fills and/or strokes it when asked. */
function roundRect(ctx, x, y, width, height, radius = 0, paint = {}) {
  [x, y, width, height].forEach((v, i) => finite(v, ['x', 'y', 'width', 'height'][i]));
  const limit = Math.min(Math.abs(width), Math.abs(height)) / 2;
  const r = Array.isArray(radius) ? radius.map((v) => Math.min(Math.max(v, 0), limit)) : Math.min(Math.max(radius, 0), limit);
  ctx.beginPath();
  ctx.roundRect(x, y, width, height, r);
  if (paint.fill) {
    ctx.fillStyle = paint.fill;
    ctx.fill();
  }
  if (paint.stroke) {
    ctx.strokeStyle = paint.stroke;
    if (paint.lineWidth !== undefined) ctx.lineWidth = paint.lineWidth;
    ctx.stroke();
  }
}

/** Starts a new path and restricts later drawing to the circle. Call inside save()/restore(). */
function clipCircle(ctx, cx, cy, radius) {
  finite(cx, 'cx');
  finite(cy, 'cy');
  finite(radius, 'radius');
  ctx.beginPath();
  ctx.arc(cx, cy, Math.max(radius, 0), 0, Math.PI * 2);
  ctx.closePath();
  ctx.clip();
}

/** Draws an image as a circle centered at (cx, cy), cropping the longer side. */
function drawAvatar(ctx, image, cx, cy, radius, ring) {
  const size = Math.min(image.width, image.height);
  const sx = (image.width - size) / 2;
  const sy = (image.height - size) / 2;
  ctx.save();
  clipCircle(ctx, cx, cy, radius);
  ctx.drawImage(image, sx, sy, size, size, cx - radius, cy - radius, radius * 2, radius * 2);
  ctx.restore();
  if (ring) {
    ctx.beginPath();
    ctx.arc(cx, cy, radius, 0, Math.PI * 2);
    ctx.strokeStyle = ring.color;
    ctx.lineWidth = ring.width;
    ctx.stroke();
  }
}

function breakWord(ctx, word, maxWidth) {
  const parts = [];
  let current = '';
  for (const ch of word) {
    if (current && ctx.measureText(current + ch).width > maxWidth) {
      parts.push(current);
      current = ch;
    } else {
      current += ch;
    }
  }
  if (current) parts.push(current);
  return parts;
}

/**
 * Splits text into lines no wider than maxWidth with the context's current font.
 * Newlines start new lines, and words wider than maxWidth are split. With maxLines the
 * result is cut and the last line ends in an ellipsis.
 */
function wrapText(ctx, text, maxWidth, options = {}) {
  finite(maxWidth, 'maxWidth');
  const { maxLines = Infinity, ellipsis = '\u2026' } = options;
  const lines = [];
  for (const paragraph of String(text).split(/\r?\n/)) {
    let line = '';
    for (const word of paragraph.split(/\s+/).filter(Boolean)) {
      const candidate = line ? `${line} ${word}` : word;
      if (ctx.measureText(candidate).width <= maxWidth) {
        line = candidate;
        continue;
      }
      if (line) lines.push(line);
      line = '';
      if (ctx.measureText(word).width <= maxWidth) {
        line = word;
      } else {
        const parts = breakWord(ctx, word, maxWidth);
        line = parts.pop() ?? '';
        lines.push(...parts);
      }
    }
    lines.push(line);
  }
  if (lines.length <= maxLines) return lines;
  const kept = lines.slice(0, Math.max(maxLines, 0));
  if (kept.length === 0) return kept;
  let last = kept[kept.length - 1];
  while (last && ctx.measureText(last + ellipsis).width > maxWidth) last = last.slice(0, -1).trimEnd();
  kept[kept.length - 1] = last + ellipsis;
  return kept;
}

function withSize(font, size) {
  const replaced = font.replace(/(^|\s)\d+(\.\d+)?px(\/\S+)?/, `$1${size}px`);
  if (replaced === font && !/\d+(\.\d+)?px/.test(font)) throw invalid(`cannot find a pixel size in font "${font}"`);
  return replaced;
}

/**
 * Picks the largest font size from maxSize down to minSize (whole pixels) at which the
 * text fits maxWidth, sets it on the context and returns { size, font, width, fits }.
 * If even minSize does not fit, minSize is used and fits is false.
 */
function fitText(ctx, text, maxWidth, options = {}) {
  finite(maxWidth, 'maxWidth');
  const { maxSize = 48, minSize = 10 } = options;
  const base = options.font ?? ctx.font;
  let low = Math.ceil(minSize);
  let high = Math.floor(maxSize);
  if (low > high) throw invalid('minSize must not be larger than maxSize');
  const widthAt = (size) => {
    ctx.font = withSize(base, size);
    return ctx.measureText(String(text)).width;
  };
  let best = low;
  while (low <= high) {
    const mid = (low + high) >> 1;
    if (widthAt(mid) <= maxWidth) {
      best = mid;
      low = mid + 1;
    } else {
      high = mid - 1;
    }
  }
  const width = widthAt(best);
  return { size: best, font: ctx.font, width, fits: width <= maxWidth };
}

/** Draws a rounded progress bar. `value` is clamped to 0..1. */
function progressBar(ctx, x, y, width, height, value, options = {}) {
  finite(value, 'value');
  const { background = '#3a3d45', foreground = '#5865f2', radius = height / 2, border } = options;
  const ratio = Math.min(Math.max(value, 0), 1);
  ctx.save();
  roundRect(ctx, x, y, width, height, radius, { fill: background });
  if (ratio > 0) {
    ctx.beginPath();
    ctx.roundRect(x, y, width, height, Math.min(radius, height / 2));
    ctx.clip();
    const fill = ctx.createLinearGradient(x, 0, x + width, 0);
    const stops = Array.isArray(foreground) ? foreground : [foreground, foreground];
    stops.forEach((color, i) => fill.addColorStop(i / (stops.length - 1), color));
    ctx.fillStyle = fill;
    ctx.fillRect(x, y, width * ratio, height);
  }
  ctx.restore();
  if (border) roundRect(ctx, x, y, width, height, radius, { stroke: border.color, lineWidth: border.width });
}

function compact(n) {
  const v = Number(n);
  if (!Number.isFinite(v)) throw invalid('numbers on a card must be finite');
  if (Math.abs(v) >= 1e6) return `${(v / 1e6).toFixed(1).replace(/\.0$/, '')}M`;
  if (Math.abs(v) >= 1e4) return `${(v / 1e3).toFixed(1).replace(/\.0$/, '')}K`;
  return String(Math.round(v));
}

const THEME = { background: '#1e1f26', panel: '#2b2d36', text: '#ffffff', muted: '#a3a6b1', accent: '#5865f2' };

async function resolveImage(value) {
  if (value === undefined || value === null) return null;
  return value instanceof Image ? value : loadAvatar(value);
}

async function paintBackground(ctx, width, height, options, radius) {
  roundRect(ctx, 0, 0, width, height, radius, { fill: options.background ?? THEME.background });
  const image = await resolveImage(options.backgroundImage);
  if (image) {
    ctx.save();
    ctx.beginPath();
    ctx.roundRect(0, 0, width, height, radius);
    ctx.clip();
    const scale = Math.max(width / image.width, height / image.height);
    ctx.globalAlpha = options.backgroundOpacity ?? 0.35;
    ctx.drawImage(image, (width - image.width * scale) / 2, (height - image.height * scale) / 2, image.width * scale, image.height * scale);
    ctx.restore();
  }
}

/**
 * Renders a level card and returns the Canvas. Needs a registered font (options.fontFamily).
 * Required: username, level, xp, requiredXp. Optional: rank, avatar, colors, size.
 */
async function rankCard(options) {
  if (!options || typeof options !== 'object') throw invalid('rankCard needs an options object');
  const { username, level, xp, requiredXp, rank, fontFamily = 'sans-serif' } = options;
  if (typeof username !== 'string') throw invalid('username must be a string');
  finite(level, 'level');
  finite(xp, 'xp');
  finite(requiredXp, 'requiredXp');
  const width = options.width ?? 934;
  const height = options.height ?? 282;
  const accent = options.accent ?? THEME.accent;
  const canvas = createCanvas(width, height);
  const ctx = canvas.getContext('2d');

  await paintBackground(ctx, width, height, options, 24);
  const pad = height * 0.12;
  const avatarRadius = (height - pad * 2) / 2;
  const avatar = await resolveImage(options.avatar);
  const cx = pad + avatarRadius;
  const cy = height / 2;
  if (avatar) drawAvatar(ctx, avatar, cx, cy, avatarRadius, { color: accent, width: 6 });
  else {
    ctx.beginPath();
    ctx.arc(cx, cy, avatarRadius, 0, Math.PI * 2);
    ctx.fillStyle = THEME.panel;
    ctx.fill();
  }

  const left = cx + avatarRadius + pad;
  const right = width - pad;
  ctx.textBaseline = 'alphabetic';
  ctx.fillStyle = options.textColor ?? THEME.text;
  ctx.font = `bold 40px ${fontFamily}`;
  fitText(ctx, username, right - left - 260, { maxSize: 40, minSize: 18, font: ctx.font });
  ctx.textAlign = 'left';
  ctx.fillText(username, left, cy - 4);

  ctx.textAlign = 'right';
  ctx.fillStyle = accent;
  ctx.font = `bold 30px ${fontFamily}`;
  const levelText = `LEVEL ${compact(level)}`;
  ctx.fillText(levelText, right, pad + 34);
  if (rank !== undefined) {
    ctx.fillStyle = options.textColor ?? THEME.text;
    ctx.font = `bold 30px ${fontFamily}`;
    ctx.fillText(`#${compact(rank)}`, right - ctx.measureText(levelText).width - 24, pad + 34);
  }

  const barY = cy + 22;
  const barH = 34;
  progressBar(ctx, left, barY, right - left, barH, requiredXp > 0 ? xp / requiredXp : 0, {
    background: THEME.panel,
    foreground: options.barColors ?? [accent, accent],
  });
  ctx.textAlign = 'left';
  ctx.fillStyle = THEME.muted;
  ctx.font = `22px ${fontFamily}`;
  ctx.fillText(`${compact(xp)} / ${compact(requiredXp)} XP`, left, barY + barH + 34);
  return canvas;
}

/**
 * Renders a profile card and returns the Canvas.
 * Required: username. Optional: avatar, tag, bio, stats [{ label, value }] (up to 4), colors.
 */
async function profileCard(options) {
  if (!options || typeof options !== 'object') throw invalid('profileCard needs an options object');
  const { username, tag, bio = '', stats = [], fontFamily = 'sans-serif' } = options;
  if (typeof username !== 'string') throw invalid('username must be a string');
  if (!Array.isArray(stats) || stats.length > 4) throw invalid('stats must be an array of at most 4 items');
  const width = options.width ?? 700;
  const height = options.height ?? 380;
  const accent = options.accent ?? THEME.accent;
  const canvas = createCanvas(width, height);
  const ctx = canvas.getContext('2d');

  await paintBackground(ctx, width, height, options, 24);
  ctx.fillStyle = accent;
  ctx.save();
  ctx.beginPath();
  ctx.roundRect(0, 0, width, 110, [24, 24, 0, 0]);
  ctx.clip();
  ctx.fillRect(0, 0, width, 110);
  ctx.restore();

  const radius = 62;
  const cx = 40 + radius;
  const cy = 110;
  const avatar = await resolveImage(options.avatar);
  ctx.beginPath();
  ctx.arc(cx, cy, radius + 6, 0, Math.PI * 2);
  ctx.fillStyle = options.background ?? THEME.background;
  ctx.fill();
  if (avatar) drawAvatar(ctx, avatar, cx, cy, radius);
  else {
    ctx.beginPath();
    ctx.arc(cx, cy, radius, 0, Math.PI * 2);
    ctx.fillStyle = THEME.panel;
    ctx.fill();
  }

  const left = cx + radius + 28;
  ctx.textAlign = 'left';
  ctx.fillStyle = options.textColor ?? THEME.text;
  ctx.font = `bold 38px ${fontFamily}`;
  fitText(ctx, username, width - left - 40, { maxSize: 38, minSize: 16, font: ctx.font });
  ctx.fillText(username, left, 160);
  if (tag) {
    ctx.fillStyle = THEME.muted;
    ctx.font = `22px ${fontFamily}`;
    ctx.fillText(tag, left, 190);
  }

  ctx.fillStyle = THEME.muted;
  ctx.font = `22px ${fontFamily}`;
  const lines = wrapText(ctx, bio, width - 80, { maxLines: 3 });
  lines.forEach((line, i) => ctx.fillText(line, 40, 245 + i * 28));

  if (stats.length > 0) {
    const gap = 16;
    const boxW = (width - 80 - gap * (stats.length - 1)) / stats.length;
    stats.forEach((stat, i) => {
      const x = 40 + i * (boxW + gap);
      roundRect(ctx, x, height - 90, boxW, 64, 12, { fill: THEME.panel });
      ctx.textAlign = 'center';
      ctx.fillStyle = options.textColor ?? THEME.text;
      ctx.font = `bold 26px ${fontFamily}`;
      ctx.fillText(typeof stat.value === 'number' ? compact(stat.value) : String(stat.value), x + boxW / 2, height - 54);
      ctx.fillStyle = THEME.muted;
      ctx.font = `16px ${fontFamily}`;
      ctx.fillText(String(stat.label), x + boxW / 2, height - 34);
    });
  }
  return canvas;
}

const FORMATS = {
  png: { mime: 'image/png', ext: 'png' },
  jpeg: { mime: 'image/jpeg', ext: 'jpg' },
  jpg: { mime: 'image/jpeg', ext: 'jpg' },
};

/**
 * Encodes a canvas on the thread pool and returns { attachment, name, contentType }.
 * Pass it to discord.js as `new AttachmentBuilder(a.attachment, { name: a.name })` or
 * directly in `files: [a]`.
 */
async function toAttachment(canvas, name = 'card.png', options = {}) {
  if (!canvas || typeof canvas.encode !== 'function') throw invalid('toAttachment needs an easelkit canvas');
  const explicit = options.format ?? /\.([a-z0-9]+)$/i.exec(name)?.[1].toLowerCase() ?? 'png';
  const format = FORMATS[explicit];
  if (!format) throw invalid(`unsupported attachment format "${explicit}" (use png or jpeg)`);
  const finalName = /\.[a-z0-9]+$/i.test(name) ? name : `${name}.${format.ext}`;
  const attachment = await canvas.encode(format.mime, format.ext === 'jpg' && options.quality !== undefined ? { quality: options.quality } : undefined);
  return { attachment, name: finalName, contentType: format.mime };
}

module.exports = { loadAvatar, roundRect, clipCircle, drawAvatar, wrapText, fitText, progressBar, rankCard, profileCard, toAttachment };
