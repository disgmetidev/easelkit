'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const { createCanvas, loadImage } = require('../packages/easelkit');
const d = require('../packages/easelkit/discord/index.cjs');
const { pixelAt, pixelsOf } = require('./helpers/compare.cjs');
const { registerTestFonts } = require('./helpers/fonts.cjs');

registerTestFonts();

const code = (expected) => (err) => err.code === expected;
const FONT = 'DejaVu Sans';

function textContext() {
  const ctx = createCanvas(10, 10).getContext('2d');
  ctx.font = `20px ${FONT}`;
  return ctx;
}

function solidPng(r, g, b, size = 8) {
  const canvas = createCanvas(size, size);
  const ctx = canvas.getContext('2d');
  ctx.fillStyle = `rgb(${r},${g},${b})`;
  ctx.fillRect(0, 0, size, size);
  return canvas.toBuffer('image/png');
}

test('wrapText wraps at word boundaries and keeps explicit newlines', () => {
  const ctx = textContext();
  const width = ctx.measureText('hello world').width + 1;
  assert.deepEqual(d.wrapText(ctx, 'hello world again', width), ['hello world', 'again']);
  assert.deepEqual(d.wrapText(ctx, 'a\nb', 500), ['a', 'b']);
  assert.deepEqual(d.wrapText(ctx, '', 100), ['']);
  for (const line of d.wrapText(ctx, 'one two three four five six seven', 120)) {
    assert.ok(ctx.measureText(line).width <= 120);
  }
});

test('wrapText splits words wider than the line', () => {
  const ctx = textContext();
  const lines = d.wrapText(ctx, 'Supercalifragilisticexpialidocious', 80);
  assert.ok(lines.length > 1);
  assert.equal(lines.join(''), 'Supercalifragilisticexpialidocious');
  for (const line of lines) assert.ok(ctx.measureText(line).width <= 80);
});

test('wrapText with maxLines ends in an ellipsis that still fits', () => {
  const ctx = textContext();
  const lines = d.wrapText(ctx, 'one two three four five six seven eight nine ten', 110, { maxLines: 2 });
  assert.equal(lines.length, 2);
  assert.ok(lines[1].endsWith('\u2026'));
  assert.ok(ctx.measureText(lines[1]).width <= 110);
  assert.deepEqual(d.wrapText(ctx, 'abc', 100, { maxLines: 0 }), []);
  assert.throws(() => d.wrapText(ctx, 'x', NaN), code('ERR_INVALID_ARGUMENT'));
});

test('fitText finds the largest size that fits', () => {
  const ctx = textContext();
  const text = 'A fairly long username';
  const result = d.fitText(ctx, text, 200, { maxSize: 40, minSize: 8 });
  assert.ok(result.fits);
  assert.ok(result.width <= 200);
  assert.equal(ctx.font, result.font);
  ctx.font = `${result.size + 1}px ${FONT}`;
  assert.ok(ctx.measureText(text).width > 200 || result.size === 40);

  const tiny = d.fitText(ctx, text, 5, { maxSize: 20, minSize: 12 });
  assert.equal(tiny.size, 12);
  assert.equal(tiny.fits, false);
  assert.throws(() => d.fitText(ctx, text, 100, { minSize: 30, maxSize: 20 }), code('ERR_INVALID_ARGUMENT'));
});

test('roundRect clamps the radius, fills and strokes', () => {
  const canvas = createCanvas(40, 40);
  const ctx = canvas.getContext('2d');
  d.roundRect(ctx, 0, 0, 40, 40, 1000, { fill: '#ff0000' });
  assert.deepEqual(pixelAt(canvas, 20, 20), [255, 0, 0, 255]);
  assert.equal(pixelAt(canvas, 1, 1)[3], 0, 'corner is cut');
  d.roundRect(ctx, 5, 5, 30, 30, 0, { stroke: '#00ff00', lineWidth: 4 });
  assert.deepEqual(pixelAt(canvas, 20, 5), [0, 255, 0, 255]);
  assert.throws(() => d.roundRect(ctx, 0, 0, NaN, 5), code('ERR_INVALID_ARGUMENT'));
});

test('clipCircle restricts drawing', () => {
  const canvas = createCanvas(40, 40);
  const ctx = canvas.getContext('2d');
  ctx.save();
  d.clipCircle(ctx, 20, 20, 10);
  ctx.fillStyle = '#0000ff';
  ctx.fillRect(0, 0, 40, 40);
  ctx.restore();
  assert.deepEqual(pixelAt(canvas, 20, 20), [0, 0, 255, 255]);
  assert.equal(pixelAt(canvas, 2, 2)[3], 0);
  assert.equal(pixelAt(canvas, 20, 35)[3], 0);
});

test('progressBar clamps the value and supports gradients', () => {
  const canvas = createCanvas(100, 20);
  const ctx = canvas.getContext('2d');
  d.progressBar(ctx, 0, 0, 100, 20, 0.5, { background: '#000000', foreground: '#ff0000' });
  assert.deepEqual(pixelAt(canvas, 25, 10), [255, 0, 0, 255]);
  assert.deepEqual(pixelAt(canvas, 75, 10), [0, 0, 0, 255]);

  const over = createCanvas(100, 20);
  d.progressBar(over.getContext('2d'), 0, 0, 100, 20, 7, { foreground: ['#ff0000', '#0000ff'] });
  assert.ok(pixelAt(over, 95, 10)[2] > 200, 'full bar reaches the last color');
  const under = createCanvas(100, 20);
  d.progressBar(under.getContext('2d'), 0, 0, 100, 20, -3, { background: '#102030' });
  assert.deepEqual(pixelAt(under, 50, 10), [16, 32, 48, 255]);
  assert.throws(() => d.progressBar(ctx, 0, 0, 10, 10, NaN), code('ERR_INVALID_ARGUMENT'));
});

test('loadAvatar accepts buffers, images, user-like objects and a fallback', async () => {
  const red = solidPng(255, 0, 0);
  const fromBuffer = await d.loadAvatar(red);
  assert.equal(fromBuffer.width, 8);
  assert.equal(await d.loadAvatar(fromBuffer), fromBuffer);

  let seen;
  const user = {
    displayAvatarURL(options) {
      seen = options;
      return `data:image/png;base64,${red.toString('base64')}`;
    },
  };
  assert.equal((await d.loadAvatar(user, { size: 64 })).width, 8);
  assert.equal(seen.size, 64);
  assert.equal(seen.forceStatic, true);

  const noAvatar = { avatarURL: () => null };
  const fallback = await d.loadAvatar(noAvatar, { fallback: red });
  assert.equal(fallback.width, 8);
  await assert.rejects(d.loadAvatar(Buffer.from('nope')), code('ERR_IMAGE_DECODE'));
  await assert.rejects(d.loadAvatar('/definitely/not/here.png'), code('ERR_IMAGE_LOAD'));
  assert.equal((await d.loadAvatar('/definitely/not/here.png', { fallback: red })).width, 8);
});

test('rankCard draws the avatar, the bar and the text', async () => {
  const avatar = solidPng(0, 200, 0, 64);
  const canvas = await d.rankCard({
    username: 'SomeVeryLongUsernameThatNeedsShrinking',
    avatar,
    level: 12,
    rank: 3,
    xp: 750,
    requiredXp: 1000,
    fontFamily: FONT,
    accent: '#ff8800',
    background: '#101010',
  });
  assert.equal(canvas.width, 934);
  assert.equal(canvas.height, 282);
  const radius = (282 - 282 * 0.12 * 2) / 2;
  const cx = 282 * 0.12 + radius;
  assert.deepEqual(pixelAt(canvas, Math.round(cx), 141), [0, 200, 0, 255]);
  assert.equal(pixelAt(canvas, 2, 2)[3], 0, 'card corners are rounded');
  const { data, width } = pixelsOf(canvas);
  let accentPixels = 0;
  for (let i = 0; i < data.length; i += 4) if (data[i] === 255 && data[i + 1] === 136 && data[i + 2] === 0) accentPixels++;
  assert.ok(accentPixels > 2000, `bar and level use the accent (${accentPixels} pixels, width ${width})`);
});

test('rankCard validates input and works without an avatar', async () => {
  await assert.rejects(d.rankCard(), code('ERR_INVALID_ARGUMENT'));
  await assert.rejects(d.rankCard({ username: 5, level: 1, xp: 1, requiredXp: 2 }), code('ERR_INVALID_ARGUMENT'));
  await assert.rejects(d.rankCard({ username: 'a', level: NaN, xp: 1, requiredXp: 2 }), code('ERR_INVALID_ARGUMENT'));
  const canvas = await d.rankCard({ username: 'a', level: 1, xp: 5, requiredXp: 0, fontFamily: FONT });
  assert.equal(canvas.width, 934);
});

test('profileCard lays out bio and stats', async () => {
  const canvas = await d.profileCard({
    username: 'Nico',
    tag: '@nico',
    bio: 'Writes Rust and TypeScript. '.repeat(10),
    stats: [{ label: 'Messages', value: 12345 }, { label: 'Joined', value: '2021' }],
    roles: [{ name: 'Admin', color: '#ff0000' }, 'Builder'],
    status: 'idle',
    avatar: solidPng(10, 20, 200, 32),
    fontFamily: FONT,
    accent: '#445566',
    background: '#111111',
  });
  assert.equal(canvas.width, 760);
  assert.equal(canvas.height, 480);
  assert.deepEqual(pixelAt(canvas, 44 + 62, 140), [10, 20, 200, 255], 'avatar is centered on the banner edge');
  const [r, g, b, alpha] = pixelAt(canvas, 600, 20);
  assert.equal(alpha, 255);
  assert.ok(b > r && b > g, 'banner is tinted with the accent');
  await assert.rejects(d.profileCard({ username: 'x', stats: [1, 2, 3, 4, 5] }), code('ERR_INVALID_ARGUMENT'));
  await assert.rejects(d.profileCard({}), code('ERR_INVALID_ARGUMENT'));
  await assert.rejects(d.profileCard({ username: 'x', roles: [1, 2, 3, 4, 5] }), code('ERR_INVALID_ARGUMENT'));
  await assert.rejects(d.profileCard({ username: 'x', status: 'busy' }), code('ERR_INVALID_ARGUMENT'));
});

test('banner cards draw the avatar and use the accent', async () => {
  const avatar = solidPng(0, 200, 0, 64);
  const pad = 300 * 0.14;
  const cx = Math.round(pad + (300 - pad * 2) / 2);
  const common = { username: 'a-rather-long-username-for-the-banner-width', avatar, fontFamily: FONT, accent: '#ff8800', background: '#101010' };
  const cards = [
    await d.welcomeCard({ ...common, serverName: 'Test', memberCount: 12345 }),
    await d.boostCard({ ...common, serverName: 'Test', boosts: 14, tier: 2 }),
    await d.levelUpCard({ ...common, level: 7, previousLevel: 6, reward: 'A role' }),
  ];
  for (const canvas of cards) {
    assert.equal(canvas.width, 1000);
    assert.equal(canvas.height, 300);
    assert.deepEqual(pixelAt(canvas, cx, 150), [0, 200, 0, 255]);
    assert.equal(pixelAt(canvas, 2, 2)[3], 0, 'corners are rounded');
    const { data } = pixelsOf(canvas);
    let accent = 0;
    for (let i = 0; i < data.length; i += 4) if (data[i] === 255 && data[i + 1] === 136 && data[i + 2] === 0) accent++;
    assert.ok(accent > 1500, `accent pixels: ${accent}`);
  }
});

test('banner cards validate input and work with only a username', async () => {
  for (const make of [d.welcomeCard, d.boostCard]) {
    await assert.rejects(make(), code('ERR_INVALID_ARGUMENT'));
    await assert.rejects(make({ username: 5 }), code('ERR_INVALID_ARGUMENT'));
    assert.equal((await make({ username: 'a', fontFamily: FONT })).width, 1000);
  }
  await assert.rejects(d.levelUpCard({ username: 'a' }), code('ERR_INVALID_ARGUMENT'));
  await assert.rejects(d.welcomeCard({ username: 'a', memberCount: Infinity }), code('ERR_INVALID_ARGUMENT'));
  assert.equal((await d.levelUpCard({ username: 'a', level: 2, fontFamily: FONT, width: 800, height: 240 })).height, 240);
});

test('toAttachment encodes png and jpeg with names and content types', async () => {
  const canvas = createCanvas(20, 20);
  canvas.getContext('2d').fillRect(0, 0, 20, 20);
  const png = await d.toAttachment(canvas);
  assert.equal(png.name, 'card.png');
  assert.equal(png.contentType, 'image/png');
  assert.equal(png.attachment.subarray(1, 4).toString(), 'PNG');

  const jpg = await d.toAttachment(canvas, 'photo.jpg', { quality: 0.9 });
  assert.equal(jpg.contentType, 'image/jpeg');
  assert.equal(jpg.attachment[0], 0xff);
  assert.equal((await d.toAttachment(canvas, 'noext', { format: 'jpeg' })).name, 'noext.jpg');
  assert.equal((await d.toAttachment(canvas, 'a.png', { quality: 0.5 })).contentType, 'image/png');
  await assert.rejects(d.toAttachment(canvas, 'x.gif'), code('ERR_INVALID_ARGUMENT'));
  await assert.rejects(d.toAttachment({}), code('ERR_INVALID_ARGUMENT'));
  await assert.rejects(d.toAttachment(createCanvas(0, 5)), code('ERR_EMPTY_CANVAS'));
});

test('the module does not depend on discord.js and has an ES entry', async () => {
  const esm = await import('../packages/easelkit/discord/index.mjs');
  assert.equal(esm.wrapText, d.wrapText);
  assert.equal(typeof esm.default.rankCard, 'function');
  const pkg = require('../packages/easelkit/package.json');
  assert.equal(pkg.dependencies, undefined);
  assert.ok(pkg.exports['./discord']);
  assert.ok(pkg.files.includes('discord/'));
  void loadImage;
});
