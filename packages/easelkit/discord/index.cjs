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

const THEME = { background: '#1e1f22', panel: '#2b2d31', raised: '#313338', text: '#f2f3f5', muted: '#b5bac1', dim: '#80848e', accent: '#5865f2' };
const STATUS = { online: '#23a559', idle: '#f0b232', dnd: '#f23f43', offline: '#80848e' };
const TAU = Math.PI * 2;

async function resolveImage(value) {
  if (value === undefined || value === null) return null;
  return value instanceof Image ? value : loadAvatar(value);
}

/** "#rgb" or "#rrggbb" with an alpha; any other color string is returned unchanged. */
function withAlpha(color, alpha) {
  const m = /^#([0-9a-f]{3}|[0-9a-f]{6})$/i.exec(color);
  if (!m) return color;
  const hex = m[1].length === 3 ? [...m[1]].map((c) => c + c).join('') : m[1];
  const [r, g, b] = [0, 2, 4].map((i) => parseInt(hex.slice(i, i + 2), 16));
  return `rgba(${r}, ${g}, ${b}, ${alpha})`;
}

/** Small seeded generator so a card looks the same every time it is drawn for the same user. */
function random(seed) {
  let h = 2166136261;
  for (const ch of String(seed)) h = Math.imul(h ^ ch.charCodeAt(0), 16777619);
  return () => {
    h += 0x6d2b79f5;
    let t = h;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

function normalizeStatus(status) {
  if (status === undefined) return null;
  if (!(status in STATUS)) throw invalid('status must be online, idle, dnd or offline');
  return STATUS[status];
}

/**
 * Card background: the base color, the avatar (or backgroundImage) blurred behind everything,
 * a dot grid, a shade for legibility and a glow of the accent color in the top right corner.
 */
async function paintBackdrop(ctx, width, height, radius, options, avatar, accent) {
  ctx.save();
  ctx.beginPath();
  ctx.roundRect(0, 0, width, height, radius);
  ctx.clip();
  ctx.fillStyle = options.background ?? THEME.background;
  ctx.fillRect(0, 0, width, height);

  const custom = await resolveImage(options.backgroundImage);
  const image = custom ?? (options.backdrop === false ? null : avatar);
  if (image) {
    const scale = Math.max(width / image.width, height / image.height) * (custom ? 1 : 1.25);
    ctx.globalAlpha = options.backgroundOpacity ?? (custom ? 0.35 : 0.55);
    if (!custom) ctx.filter = 'blur(26px)';
    ctx.drawImage(image, (width - image.width * scale) / 2, (height - image.height * scale) / 2, image.width * scale, image.height * scale);
    ctx.filter = 'none';
    ctx.globalAlpha = 1;
  }

  const shade = ctx.createLinearGradient(0, 0, width, 0);
  shade.addColorStop(0, 'rgba(0, 0, 0, 0.1)');
  shade.addColorStop(1, 'rgba(0, 0, 0, 0.5)');
  ctx.fillStyle = shade;
  ctx.fillRect(0, 0, width, height);

  const glow = ctx.createRadialGradient(width * 0.92, height * 0.05, 0, width * 0.92, height * 0.05, width * 0.55);
  glow.addColorStop(0, withAlpha(accent, 0.5));
  glow.addColorStop(1, withAlpha(accent, 0));
  ctx.fillStyle = glow;
  ctx.fillRect(0, 0, width, height);

  ctx.fillStyle = 'rgba(255, 255, 255, 0.05)';
  for (let y = 14; y < height; y += 22) for (let x = 14; x < width; x += 22) ctx.fillRect(x, y, 2, 2);
  ctx.restore();
}

/** Avatar with an accent ring, a dark gap and a glow; an optional status dot at the bottom right. */
function paintAvatar(ctx, avatar, cx, cy, radius, accent, statusColor) {
  ctx.save();
  ctx.shadowColor = withAlpha(accent, 0.75);
  ctx.shadowBlur = 36;
  ctx.beginPath();
  ctx.arc(cx, cy, radius + 8, 0, TAU);
  ctx.fillStyle = accent;
  ctx.fill();
  ctx.restore();
  ctx.beginPath();
  ctx.arc(cx, cy, radius + 4, 0, TAU);
  ctx.fillStyle = THEME.background;
  ctx.fill();
  if (avatar) drawAvatar(ctx, avatar, cx, cy, radius);
  else {
    ctx.beginPath();
    ctx.arc(cx, cy, radius, 0, TAU);
    ctx.fillStyle = THEME.panel;
    ctx.fill();
  }
  if (statusColor) {
    const r = Math.max(radius * 0.2, 6);
    const x = cx + radius * 0.74;
    const y = cy + radius * 0.74;
    ctx.beginPath();
    ctx.arc(x, y, r + 5, 0, TAU);
    ctx.fillStyle = THEME.background;
    ctx.fill();
    ctx.beginPath();
    ctx.arc(x, y, r, 0, TAU);
    ctx.fillStyle = statusColor;
    ctx.fill();
  }
}

function hexagon(ctx, cx, cy, r) {
  ctx.beginPath();
  for (let i = 0; i < 6; i++) {
    const a = (Math.PI / 3) * i - Math.PI / 2;
    ctx.lineTo(cx + r * Math.cos(a), cy + r * Math.sin(a));
  }
  ctx.closePath();
}

function sparkle(ctx, x, y, r, color) {
  ctx.beginPath();
  ctx.moveTo(x, y - r);
  ctx.quadraticCurveTo(x, y, x + r, y);
  ctx.quadraticCurveTo(x, y, x, y + r);
  ctx.quadraticCurveTo(x, y, x - r, y);
  ctx.quadraticCurveTo(x, y, x, y - r);
  ctx.fillStyle = color;
  ctx.fill();
}

function confetti(ctx, rand, x0, y0, x1, y1, count, colors, avoid) {
  for (let i = 0; i < count; i++) {
    const x = x0 + rand() * (x1 - x0);
    const y = y0 + rand() * (y1 - y0);
    const size = 5 + rand() * 9;
    const turn = rand() * TAU;
    const alpha = 0.35 + rand() * 0.4;
    const color = colors[Math.floor(rand() * colors.length)];
    const round = rand() < 0.35;
    if (avoid && x > avoid[0] && x < avoid[2] && y > avoid[1] && y < avoid[3]) continue;
    ctx.save();
    ctx.translate(x, y);
    ctx.rotate(turn);
    ctx.globalAlpha = alpha;
    ctx.fillStyle = color;
    if (round) {
      ctx.beginPath();
      ctx.arc(0, 0, size / 2, 0, TAU);
      ctx.fill();
    } else {
      ctx.fillRect(-size / 2, -size / 4, size, size / 2);
    }
    ctx.restore();
  }
}

/** A pill with text; returns its width. `tint` fills it with a faint version of the color. */
function chip(ctx, fontFamily, text, x, y, options = {}) {
  const { color = THEME.text, tint, dot, size = 18, height = 34 } = options;
  ctx.save();
  ctx.font = `bold ${size}px ${fontFamily}`;
  const padX = height / 2 + 2;
  const textWidth = ctx.measureText(text).width;
  const width = textWidth + padX * 2 + (dot ? 18 : 0);
  roundRect(ctx, x, y, width, height, height / 2, { fill: 'rgba(0, 0, 0, 0.38)' });
  if (tint) {
    ctx.globalAlpha = 0.22;
    roundRect(ctx, x, y, width, height, height / 2, { fill: tint });
    ctx.globalAlpha = 1;
  }
  let tx = x + padX;
  if (dot) {
    ctx.beginPath();
    ctx.arc(tx + 5, y + height / 2, 5, 0, TAU);
    ctx.fillStyle = dot;
    ctx.fill();
    tx += 18;
  }
  ctx.fillStyle = color;
  ctx.textAlign = 'left';
  ctx.textBaseline = 'alphabetic';
  ctx.fillText(text, tx, y + height / 2 + size * 0.35);
  ctx.restore();
  return width;
}

/**
 * Renders a level card and returns the Canvas. Needs a registered font (options.fontFamily).
 * Required: username, level, xp, requiredXp. Optional: rank, avatar, status, colors, size.
 */
async function rankCard(options) {
  if (!options || typeof options !== 'object') throw invalid('rankCard needs an options object');
  const { username, level, xp, requiredXp, rank, fontFamily = 'sans-serif' } = options;
  if (typeof username !== 'string') throw invalid('username must be a string');
  finite(level, 'level');
  finite(xp, 'xp');
  finite(requiredXp, 'requiredXp');
  const status = normalizeStatus(options.status);
  const width = options.width ?? 934;
  const height = options.height ?? 282;
  const accent = options.accent ?? THEME.accent;
  const canvas = createCanvas(width, height);
  const ctx = canvas.getContext('2d');

  const avatar = await resolveImage(options.avatar);
  await paintBackdrop(ctx, width, height, 24, options, avatar, accent);
  const pad = height * 0.12;
  const avatarRadius = (height - pad * 2) / 2;
  const cx = pad + avatarRadius;
  const cy = height / 2;
  paintAvatar(ctx, avatar, cx, cy, avatarRadius, accent, status);

  const left = cx + avatarRadius + pad;
  const right = width - pad;
  const text = options.textColor ?? THEME.text;
  ctx.textBaseline = 'alphabetic';
  ctx.textAlign = 'left';
  ctx.fillStyle = text;
  ctx.font = `bold 40px ${fontFamily}`;
  fitText(ctx, username, right - left - 250, { maxSize: 40, minSize: 18, font: ctx.font });
  ctx.fillText(username, left, cy - 14);

  ctx.textAlign = 'right';
  ctx.fillStyle = accent;
  ctx.font = `bold 34px ${fontFamily}`;
  const levelText = `LEVEL ${compact(level)}`;
  ctx.fillText(levelText, right, pad + 36);
  if (rank !== undefined) {
    ctx.fillStyle = THEME.muted;
    ctx.font = `bold 26px ${fontFamily}`;
    ctx.fillText(`RANK #${compact(rank)}`, right, pad + 68);
  }

  const ratio = requiredXp > 0 ? Math.min(Math.max(xp / requiredXp, 0), 1) : 0;
  const barY = cy + 20;
  const barH = 34;
  ctx.save();
  ctx.shadowColor = withAlpha(accent, 0.6);
  ctx.shadowBlur = 14;
  progressBar(ctx, left, barY, right - left, barH, ratio, { background: 'rgba(0, 0, 0, 0.45)', foreground: options.barColors ?? [accent, accent] });
  ctx.restore();
  ctx.textAlign = 'left';
  ctx.fillStyle = THEME.muted;
  ctx.font = `22px ${fontFamily}`;
  ctx.fillText(`${compact(xp)} / ${compact(requiredXp)} XP`, left, barY + barH + 34);
  ctx.textAlign = 'right';
  ctx.fillStyle = text;
  ctx.font = `bold 22px ${fontFamily}`;
  ctx.fillText(`${Math.round(ratio * 100)}%`, right, barY + barH + 34);
  return canvas;
}

/**
 * Renders a profile card and returns the Canvas.
 * Required: username. Optional: avatar, tag, bio, status, roles [{ name, color }] (up to 4),
 * stats [{ label, value }] (up to 4), colors, size (760x480 by default).
 */
async function profileCard(options) {
  if (!options || typeof options !== 'object') throw invalid('profileCard needs an options object');
  const { username, tag, bio = '', stats = [], roles = [], fontFamily = 'sans-serif' } = options;
  if (typeof username !== 'string') throw invalid('username must be a string');
  if (!Array.isArray(stats) || stats.length > 4) throw invalid('stats must be an array of at most 4 items');
  if (!Array.isArray(roles) || roles.length > 4) throw invalid('roles must be an array of at most 4 items');
  const status = normalizeStatus(options.status);
  const width = options.width ?? 760;
  const height = options.height ?? 480;
  const accent = options.accent ?? THEME.accent;
  const text = options.textColor ?? THEME.text;
  const canvas = createCanvas(width, height);
  const ctx = canvas.getContext('2d');
  const avatar = await resolveImage(options.avatar);

  ctx.save();
  ctx.beginPath();
  ctx.roundRect(0, 0, width, height, 24);
  ctx.clip();
  ctx.fillStyle = options.background ?? THEME.background;
  ctx.fillRect(0, 0, width, height);

  const bannerH = 140;
  ctx.beginPath();
  ctx.rect(0, 0, width, bannerH);
  ctx.clip();
  const banner = await resolveImage(options.backgroundImage);
  const art = banner ?? avatar;
  if (art) {
    const scale = Math.max(width / art.width, bannerH / art.height) * (banner ? 1 : 1.6);
    if (!banner) ctx.filter = 'blur(12px)';
    ctx.drawImage(art, (width - art.width * scale) / 2, (bannerH - art.height * scale) / 2, art.width * scale, art.height * scale);
    ctx.filter = 'none';
  }
  const tintBanner = ctx.createLinearGradient(0, 0, width, bannerH);
  tintBanner.addColorStop(0, withAlpha(accent, art ? 0.45 : 1));
  tintBanner.addColorStop(1, withAlpha(accent, art ? 0.8 : 0.7));
  ctx.fillStyle = tintBanner;
  ctx.fillRect(0, 0, width, bannerH);
  ctx.fillStyle = 'rgba(255, 255, 255, 0.07)';
  for (let y = 14; y < bannerH; y += 22) for (let x = 14; x < width; x += 22) ctx.fillRect(x, y, 2, 2);
  ctx.restore();

  const radius = 62;
  const cx = 44 + radius;
  const cy = bannerH;
  ctx.beginPath();
  ctx.arc(cx, cy, radius + 9, 0, TAU);
  ctx.fillStyle = options.background ?? THEME.background;
  ctx.fill();
  if (avatar) drawAvatar(ctx, avatar, cx, cy, radius);
  else {
    ctx.beginPath();
    ctx.arc(cx, cy, radius, 0, TAU);
    ctx.fillStyle = THEME.panel;
    ctx.fill();
  }
  if (status) {
    ctx.beginPath();
    ctx.arc(cx + 46, cy + 46, 19, 0, TAU);
    ctx.fillStyle = options.background ?? THEME.background;
    ctx.fill();
    ctx.beginPath();
    ctx.arc(cx + 46, cy + 46, 13, 0, TAU);
    ctx.fillStyle = status;
    ctx.fill();
  }

  const left = cx + radius + 28;
  ctx.textAlign = 'left';
  ctx.textBaseline = 'alphabetic';
  ctx.fillStyle = text;
  ctx.font = `bold 38px ${fontFamily}`;
  fitText(ctx, username, width - left - 40, { maxSize: 38, minSize: 16, font: ctx.font });
  ctx.fillText(username, left, bannerH + 52);
  if (tag) {
    ctx.fillStyle = THEME.dim;
    ctx.font = `22px ${fontFamily}`;
    ctx.fillText(tag, left, bannerH + 82);
  }

  let x = 40;
  for (const role of roles) {
    const name = typeof role === 'string' ? role : role?.name;
    if (typeof name !== 'string') throw invalid('each role needs a name');
    x += chip(ctx, fontFamily, name, x, bannerH + 112, { size: 16, height: 30, dot: role.color ?? accent }) + 10;
  }

  ctx.fillStyle = THEME.dim;
  ctx.font = `bold 15px ${fontFamily}`;
  ctx.fillText('ABOUT ME', 40, bannerH + 172);
  ctx.fillStyle = THEME.muted;
  ctx.font = `21px ${fontFamily}`;
  wrapText(ctx, bio, width - 80, { maxLines: 2 }).forEach((line, i) => ctx.fillText(line, 40, bannerH + 200 + i * 28));

  if (stats.length > 0) {
    const gap = 14;
    const boxW = (width - 80 - gap * (stats.length - 1)) / stats.length;
    const boxY = height - 96;
    stats.forEach((stat, i) => {
      const bx = 40 + i * (boxW + gap);
      roundRect(ctx, bx, boxY, boxW, 70, 14, { fill: THEME.panel });
      roundRect(ctx, bx + 14, boxY, boxW - 28, 4, 2, { fill: accent });
      const value = typeof stat.value === 'number' ? compact(stat.value) : String(stat.value);
      ctx.textAlign = 'center';
      ctx.fillStyle = text;
      ctx.font = `bold 26px ${fontFamily}`;
      fitText(ctx, value, boxW - 20, { maxSize: 26, minSize: 12, font: ctx.font });
      ctx.fillText(value, bx + boxW / 2, boxY + 42);
      ctx.fillStyle = THEME.dim;
      ctx.font = `15px ${fontFamily}`;
      ctx.fillText(String(stat.label), bx + boxW / 2, boxY + 60);
    });
  }
  return canvas;
}

/** Shared layout of the banner cards: backdrop, decoration, avatar on the left. */
async function bannerBase(options, defaults) {
  if (!options || typeof options !== 'object') throw invalid('the card needs an options object');
  if (typeof options.username !== 'string') throw invalid('username must be a string');
  const status = normalizeStatus(options.status);
  const width = options.width ?? 1000;
  const height = options.height ?? 300;
  const accent = options.accent ?? defaults.accent;
  const canvas = createCanvas(width, height);
  const ctx = canvas.getContext('2d');
  const avatar = await resolveImage(options.avatar);
  await paintBackdrop(ctx, width, height, 24, options, avatar, accent);

  const pad = height * 0.14;
  const radius = (height - pad * 2) / 2;
  const cx = pad + radius;
  const cy = height / 2;
  const rand = random(options.username);
  ctx.save();
  ctx.beginPath();
  ctx.roundRect(0, 0, width, height, 24);
  ctx.clip();
  defaults.decorate?.({ ctx, width, height, cx, cy, radius, accent, rand });
  ctx.restore();
  paintAvatar(ctx, avatar, cx, cy, radius, accent, status);

  ctx.textAlign = 'left';
  ctx.textBaseline = 'alphabetic';
  return {
    canvas,
    ctx,
    width,
    height,
    accent,
    cx,
    cy,
    radius,
    pad,
    fontFamily: options.fontFamily ?? 'sans-serif',
    left: cx + radius + pad,
    right: width - pad,
    textColor: options.textColor ?? THEME.text,
  };
}

const PARTY = ['#5865f2', '#eb459e', '#23a559', '#f0b232', '#ffffff'];

/**
 * Renders a welcome banner and returns the Canvas.
 * Required: username. Optional: avatar, status, serverName, memberCount, colors, size (1000x300 by default).
 */
async function welcomeCard(options) {
  const { memberCount, serverName } = options ?? {};
  if (memberCount !== undefined) finite(memberCount, 'memberCount');
  const base = await bannerBase(options, {
    accent: '#23a559',
    decorate: ({ ctx, width, height, rand, accent }) => confetti(ctx, rand, width * 0.3, 0, width, height, 44, [accent, ...PARTY], [width * 0.28, height * 0.06, width * 0.78, height * 0.94]),
  });
  const { ctx, left, right, cy, fontFamily, textColor, accent } = base;

  if (memberCount !== undefined) {
    ctx.save();
    ctx.globalAlpha = 0.09;
    ctx.fillStyle = '#ffffff';
    ctx.textAlign = 'right';
    ctx.font = `bold 150px ${fontFamily}`;
    ctx.fillText(`#${compact(memberCount)}`, right, cy + 56);
    ctx.restore();
  }

  chip(ctx, fontFamily, 'WELCOME', left, cy - 100, { color: accent, tint: accent });
  ctx.fillStyle = textColor;
  ctx.font = `bold 62px ${fontFamily}`;
  fitText(ctx, options.username, right - left, { maxSize: 62, minSize: 22, font: ctx.font });
  ctx.fillText(options.username, left, cy + 12);

  ctx.fillStyle = THEME.muted;
  ctx.font = `26px ${fontFamily}`;
  ctx.fillText(serverName ? `just joined ${serverName}` : 'just joined the server', left, cy + 52);
  if (memberCount !== undefined) chip(ctx, fontFamily, `Member #${compact(memberCount)}`, left, cy + 74, { size: 17, dot: accent });
  return base.canvas;
}

/** A faceted gem centered at (x, y), about `s` pixels from the center to each side. */
function gem(ctx, x, y, s, color) {
  const p = (px, py) => [x + px * s, y + py * s];
  const A = p(-1, -0.25);
  const B = p(-0.55, -0.9);
  const C = p(0.55, -0.9);
  const D = p(1, -0.25);
  const E = p(0, 1);
  const F = p(0, -0.25);
  const poly = (points, fill) => {
    ctx.beginPath();
    points.forEach(([px, py], i) => (i ? ctx.lineTo(px, py) : ctx.moveTo(px, py)));
    ctx.closePath();
    ctx.fillStyle = fill;
    ctx.fill();
  };
  ctx.save();
  ctx.shadowColor = withAlpha(color, 0.8);
  ctx.shadowBlur = 30;
  poly([A, B, C, D, E], color);
  ctx.restore();
  poly([A, B, C, D], 'rgba(255, 255, 255, 0.32)');
  poly([A, F, E], 'rgba(255, 255, 255, 0.1)');
  poly([F, D, E], 'rgba(0, 0, 0, 0.18)');
  ctx.strokeStyle = 'rgba(255, 255, 255, 0.6)';
  ctx.lineWidth = Math.max(1.5, s / 28);
  ctx.lineJoin = 'round';
  ctx.beginPath();
  [A, B, C, D, E].forEach(([px, py], i) => (i ? ctx.lineTo(px, py) : ctx.moveTo(px, py)));
  ctx.closePath();
  ctx.moveTo(...A);
  ctx.lineTo(...D);
  ctx.moveTo(...B);
  ctx.lineTo(...F);
  ctx.lineTo(...C);
  ctx.moveTo(...F);
  ctx.lineTo(...E);
  ctx.stroke();
}

/**
 * Renders a server boost banner and returns the Canvas.
 * Required: username. Optional: avatar, status, serverName, boosts (total), tier (0 to 3), colors, size.
 */
async function boostCard(options) {
  const { boosts, tier, serverName } = options ?? {};
  if (boosts !== undefined) finite(boosts, 'boosts');
  if (tier !== undefined) finite(tier, 'tier');
  const base = await bannerBase(options, {
    accent: '#ff73fa',
    decorate: ({ ctx, width, cy, accent, rand }) => {
      for (let i = 0; i < 14; i++) sparkle(ctx, width * 0.45 + rand() * width * 0.55, rand() * 300, 3 + rand() * 7, withAlpha(accent, 0.25 + rand() * 0.4));
      ctx.strokeStyle = withAlpha(accent, 0.14);
      ctx.lineWidth = 2;
      for (let r = 120; r < 420; r += 60) {
        ctx.beginPath();
        ctx.arc(width - 130, cy, r, 0, TAU);
        ctx.stroke();
      }
    },
  });
  const { ctx, left, right, cy, fontFamily, textColor, accent, width } = base;

  const gx = width - 130;
  gem(ctx, gx, cy - 6, 62, accent);
  sparkle(ctx, gx - 92, cy - 62, 13, '#ffffff');
  sparkle(ctx, gx + 88, cy + 44, 10, '#ffffff');
  sparkle(ctx, gx + 70, cy - 78, 7, '#ffffff');

  chip(ctx, fontFamily, 'SERVER BOOST', left, cy - 100, { color: accent, tint: accent });
  ctx.fillStyle = textColor;
  ctx.font = `bold 58px ${fontFamily}`;
  fitText(ctx, options.username, right - left - 190, { maxSize: 58, minSize: 22, font: ctx.font });
  ctx.fillText(options.username, left, cy + 12);
  ctx.fillStyle = THEME.muted;
  ctx.font = `26px ${fontFamily}`;
  ctx.fillText(serverName ? `boosted ${serverName}` : 'boosted the server', left, cy + 52);

  let x = left;
  if (boosts !== undefined) x += chip(ctx, fontFamily, `${compact(boosts)} boosts`, x, cy + 74, { size: 17 }) + 10;
  if (tier !== undefined) {
    x += chip(ctx, fontFamily, `Level ${compact(tier)}`, x, cy + 74, { size: 17, color: accent, tint: accent }) + 14;
    for (let i = 0; i < 3; i++) roundRect(ctx, x + i * 40, cy + 88, 32, 8, 4, { fill: i < tier ? accent : 'rgba(255, 255, 255, 0.18)' });
  }
  return base.canvas;
}

/**
 * Renders a level-up banner and returns the Canvas.
 * Required: username, level. Optional: avatar, status, previousLevel, reward (text), colors, size.
 */
async function levelUpCard(options) {
  const { level, previousLevel, reward } = options ?? {};
  if (options && typeof options === 'object') finite(level, 'level');
  if (previousLevel !== undefined) finite(previousLevel, 'previousLevel');
  const base = await bannerBase(options, {
    accent: '#f0b232',
    decorate: ({ ctx, width, height, cx, cy, accent, rand }) => {
      ctx.save();
      ctx.translate(cx, cy);
      for (let i = 0; i < 28; i++) {
        ctx.rotate(TAU / 28);
        if (i % 2) continue;
        ctx.beginPath();
        ctx.moveTo(0, 0);
        ctx.arc(0, 0, width, 0, TAU / 56);
        ctx.closePath();
        ctx.fillStyle = withAlpha(accent, 0.09);
        ctx.fill();
      }
      ctx.restore();
      confetti(ctx, rand, width * 0.3, 0, width, height, 44, [accent, ...PARTY], [width * 0.28, height * 0.04, width * 0.82, height * 0.96]);
    },
  });
  const { ctx, left, right, cx, cy, radius, fontFamily, textColor, accent } = base;

  const bx = cx + radius * 0.72;
  const by = cy + radius * 0.8;
  ctx.save();
  ctx.shadowColor = withAlpha(accent, 0.8);
  ctx.shadowBlur = 18;
  hexagon(ctx, bx, by, 40);
  ctx.fillStyle = THEME.background;
  ctx.fill();
  ctx.restore();
  hexagon(ctx, bx, by, 34);
  ctx.fillStyle = accent;
  ctx.fill();
  ctx.fillStyle = '#1e1f22';
  ctx.textAlign = 'center';
  const badge = compact(level);
  ctx.font = `bold 30px ${fontFamily}`;
  fitText(ctx, badge, 44, { maxSize: 30, minSize: 14, font: ctx.font });
  ctx.fillText(badge, bx, by + 10);
  ctx.textAlign = 'left';

  chip(ctx, fontFamily, 'LEVEL UP', left, cy - 112, { color: accent, tint: accent });
  ctx.fillStyle = textColor;
  ctx.font = `bold 38px ${fontFamily}`;
  fitText(ctx, options.username, right - left, { maxSize: 38, minSize: 18, font: ctx.font });
  ctx.fillText(options.username, left, cy - 44);

  let x = left;
  if (previousLevel !== undefined) {
    ctx.fillStyle = THEME.dim;
    ctx.font = `bold 40px ${fontFamily}`;
    const before = `LVL ${compact(previousLevel)}`;
    ctx.fillText(before, x, cy + 24);
    x += ctx.measureText(before).width + 22;
    ctx.strokeStyle = accent;
    ctx.lineWidth = 6;
    ctx.lineCap = 'round';
    ctx.lineJoin = 'round';
    ctx.beginPath();
    ctx.moveTo(x, cy + 8);
    ctx.lineTo(x + 40, cy + 8);
    ctx.moveTo(x + 28, cy - 4);
    ctx.lineTo(x + 40, cy + 8);
    ctx.lineTo(x + 28, cy + 20);
    ctx.stroke();
    x += 64;
  }
  ctx.fillStyle = accent;
  ctx.font = `bold 72px ${fontFamily}`;
  ctx.fillText(`LVL ${compact(level)}`, x, cy + 32);
  if (reward) chip(ctx, fontFamily, `Unlocked: ${reward}`, left, cy + 62, { size: 17, color: accent, tint: accent });
  return base.canvas;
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

module.exports = { loadAvatar, roundRect, clipCircle, drawAvatar, wrapText, fitText, progressBar, rankCard, profileCard, welcomeCard, boostCard, levelUpCard, toAttachment };
