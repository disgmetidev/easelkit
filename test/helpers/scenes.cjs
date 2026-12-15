'use strict';

// Drawing routines shared by the fixture tests, so a scene is described once.

function shapes(ctx) {
  ctx.fillStyle = '#f4f1ea';
  ctx.fillRect(0, 0, 200, 140);
  ctx.fillStyle = 'rgb(200, 40, 40)';
  ctx.fillRect(10, 10, 60, 40);
  ctx.strokeStyle = 'hsl(220, 70%, 40%)';
  ctx.lineWidth = 6;
  ctx.strokeRect(85, 15, 50, 40);
  ctx.beginPath();
  ctx.arc(160, 35, 22, 0, Math.PI * 2);
  ctx.fillStyle = 'rgba(30, 140, 70, 0.7)';
  ctx.fill();
  ctx.beginPath();
  ctx.ellipse(45, 100, 30, 18, Math.PI / 6, 0, Math.PI * 2);
  ctx.fillStyle = '#7a3fb0';
  ctx.fill();
  ctx.beginPath();
  ctx.roundRect(95, 75, 90, 50, [16, 4, 16, 4]);
  ctx.strokeStyle = '#222';
  ctx.lineWidth = 3;
  ctx.stroke();
  ctx.beginPath();
  ctx.moveTo(100, 120);
  ctx.quadraticCurveTo(140, 60, 180, 120);
  ctx.bezierCurveTo(160, 100, 120, 100, 100, 120);
  ctx.fillStyle = 'rgba(240, 160, 0, 0.8)';
  ctx.fill();
}

function gradients(ctx, { conic: withConic = true } = {}) {
  const linear = ctx.createLinearGradient(0, 0, 200, 0);
  linear.addColorStop(0, '#ff0044');
  linear.addColorStop(0.5, '#ffee00');
  linear.addColorStop(1, '#0044ff');
  ctx.fillStyle = linear;
  ctx.fillRect(0, 0, 200, 50);

  const radial = ctx.createRadialGradient(50, 100, 5, 60, 100, 40);
  radial.addColorStop(0, 'white');
  radial.addColorStop(1, 'rgba(0, 0, 80, 1)');
  ctx.fillStyle = radial;
  ctx.fillRect(0, 55, 100, 90);

  if (withConic) {
    const conic = ctx.createConicGradient(0, 150, 100);
    conic.addColorStop(0, 'red');
    conic.addColorStop(0.33, 'lime');
    conic.addColorStop(0.66, 'blue');
    conic.addColorStop(1, 'red');
    ctx.fillStyle = conic;
    ctx.fillRect(105, 55, 90, 90);
  }

  ctx.strokeStyle = linear;
  ctx.lineWidth = 8;
  ctx.strokeRect(4, 4, 192, 142);
}

function composite(ctx, modes) {
  const cell = 50;
  modes.forEach((mode, i) => {
    const ox = (i % 6) * cell;
    const oy = Math.floor(i / 6) * cell;
    ctx.save();
    ctx.beginPath();
    ctx.rect(ox, oy, cell, cell);
    ctx.clip();
    ctx.fillStyle = '#2a7bd6';
    ctx.fillRect(ox + 6, oy + 6, 26, 26);
    ctx.globalCompositeOperation = mode;
    ctx.fillStyle = '#e0412c';
    ctx.beginPath();
    ctx.arc(ox + 32, oy + 32, 14, 0, Math.PI * 2);
    ctx.fill();
    ctx.restore();
  });
}

function strokes(ctx) {
  ctx.fillStyle = 'white';
  ctx.fillRect(0, 0, 200, 140);
  ctx.strokeStyle = 'black';
  const caps = ['butt', 'round', 'square'];
  caps.forEach((cap, i) => {
    ctx.lineCap = cap;
    ctx.lineWidth = 14;
    ctx.beginPath();
    ctx.moveTo(20, 20 + i * 24);
    ctx.lineTo(80, 20 + i * 24);
    ctx.stroke();
  });
  const joins = ['miter', 'round', 'bevel'];
  joins.forEach((join, i) => {
    ctx.lineCap = 'butt';
    ctx.lineJoin = join;
    ctx.lineWidth = 10;
    ctx.beginPath();
    ctx.moveTo(100 + i * 32, 60);
    ctx.lineTo(112 + i * 32, 20);
    ctx.lineTo(124 + i * 32, 60);
    ctx.stroke();
  });
  ctx.lineJoin = 'miter';
  ctx.lineWidth = 4;
  ctx.setLineDash([10, 5, 2, 5]);
  ctx.lineDashOffset = 3;
  ctx.beginPath();
  ctx.moveTo(10, 100);
  ctx.lineTo(190, 100);
  ctx.stroke();
  ctx.setLineDash([]);
  ctx.save();
  ctx.translate(100, 120);
  ctx.scale(6, 1);
  ctx.lineWidth = 2;
  ctx.beginPath();
  ctx.arc(0, 0, 8, 0, Math.PI * 2);
  ctx.stroke();
  ctx.restore();
}

function clipping(ctx) {
  ctx.fillStyle = '#ddd';
  ctx.fillRect(0, 0, 200, 140);
  ctx.save();
  ctx.beginPath();
  ctx.arc(70, 70, 50, 0, Math.PI * 2);
  ctx.clip();
  ctx.fillStyle = '#e8590c';
  ctx.fillRect(0, 0, 200, 140);
  ctx.beginPath();
  ctx.rect(70, 0, 130, 140);
  ctx.clip();
  ctx.fillStyle = '#1c7ed6';
  ctx.fillRect(0, 0, 200, 140);
  ctx.restore();
  ctx.save();
  ctx.beginPath();
  ctx.rect(120, 20, 70, 100);
  ctx.rect(135, 35, 40, 70);
  ctx.clip('evenodd');
  ctx.fillStyle = '#2f9e44';
  ctx.fillRect(0, 0, 200, 140);
  ctx.restore();
}

module.exports = { shapes, gradients, composite, strokes, clipping };

function text(ctx) {
  ctx.fillStyle = '#fffdf5';
  ctx.fillRect(0, 0, 320, 240);
  ctx.fillStyle = '#1a1a1a';
  ctx.font = '28px DejaVu Sans';
  ctx.fillText('Hamburgefonstiv', 10, 36);
  ctx.font = 'bold 22px DejaVu Sans';
  ctx.fillText('Bold text 0123456789', 10, 68);
  ctx.font = 'italic 22px DejaVu Sans';
  ctx.fillText('Oblique text, quick fox', 10, 96);

  ctx.strokeStyle = '#b02a2a';
  ctx.lineWidth = 1;
  ctx.font = 'bold 44px DejaVu Sans';
  ctx.strokeText('Outline', 10, 144);

  const gradient = ctx.createLinearGradient(185, 0, 315, 0);
  gradient.addColorStop(0, '#2b6cb0');
  gradient.addColorStop(1, '#c05621');
  ctx.fillStyle = gradient;
  ctx.font = 'bold 26px DejaVu Sans';
  ctx.fillText('Gradient', 185, 144);

  ctx.strokeStyle = '#999';
  ctx.beginPath();
  ctx.moveTo(70, 155);
  ctx.lineTo(70, 215);
  ctx.moveTo(150, 175);
  ctx.lineTo(320, 175);
  ctx.stroke();
  ctx.fillStyle = '#1a1a1a';
  ctx.font = '16px DejaVu Sans';
  ctx.textAlign = 'left';
  ctx.fillText('left', 70, 170);
  ctx.textAlign = 'center';
  ctx.fillText('center', 70, 188);
  ctx.textAlign = 'right';
  ctx.fillText('right', 70, 206);
  ctx.textAlign = 'left';
  ctx.textBaseline = 'top';
  ctx.fillText('top', 155, 175);
  ctx.textBaseline = 'middle';
  ctx.fillText('middle', 195, 175);
  ctx.textBaseline = 'bottom';
  ctx.fillText('bottom', 258, 175);
  ctx.textBaseline = 'alphabetic';

  ctx.save();
  ctx.translate(250, 232);
  ctx.rotate(-Math.PI / 8);
  ctx.font = '18px DejaVu Sans';
  ctx.fillText('rotated', 0, 0);
  ctx.restore();
  ctx.font = '14px DejaVu Sans';
  ctx.letterSpacing = '3px';
  ctx.fillText('spaced', 10, 232);
  ctx.letterSpacing = '0px';
  ctx.fillText('squeezed squeezed squeezed', 90, 232, 100);
}

module.exports.text = text;

// A small colorful tile drawn with the canvas itself, used as image source.
function tile(createCanvas) {
  const canvas = createCanvas(32, 32);
  const ctx = canvas.getContext('2d');
  ctx.fillStyle = '#e63946';
  ctx.fillRect(0, 0, 16, 16);
  ctx.fillStyle = '#2a9d8f';
  ctx.fillRect(16, 0, 16, 16);
  ctx.fillStyle = '#264653';
  ctx.fillRect(0, 16, 16, 16);
  ctx.fillStyle = 'rgba(244, 162, 97, 0.6)';
  ctx.fillRect(16, 16, 16, 16);
  ctx.strokeStyle = 'white';
  ctx.lineWidth = 2;
  ctx.beginPath();
  ctx.arc(16, 16, 9, 0, Math.PI * 2);
  ctx.stroke();
  return canvas;
}

function images(ctx, image) {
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
  ctx.drawImage(image, -20, -20, 40, 40);
  ctx.restore();
  ctx.save();
  ctx.globalAlpha = 0.5;
  ctx.drawImage(image, 100, 90, 48, 48);
  ctx.restore();
  ctx.save();
  ctx.globalCompositeOperation = 'multiply';
  ctx.fillStyle = '#ffd166';
  ctx.fillRect(160, 90, 40, 40);
  ctx.drawImage(image, 160, 90, 48, 48);
  ctx.restore();
  ctx.save();
  ctx.beginPath();
  ctx.arc(225, 150, 22, 0, Math.PI * 2);
  ctx.clip();
  ctx.drawImage(image, 200, 125, 50, 50);
  ctx.restore();
  ctx.save();
  ctx.translate(120, 175);
  ctx.scale(1, -1);
  ctx.drawImage(image, 0, 0, 24, 24);
  ctx.restore();
  ctx.drawImage(image, 8, 8, 3, 3, 150, 150, 8, 8);
}

module.exports.tile = tile;
module.exports.images = images;

function effects(ctx, createCanvas, Path2D) {
  ctx.fillStyle = '#f4f1de';
  ctx.fillRect(0, 0, 320, 200);

  ctx.save();
  ctx.shadowColor = 'rgba(0, 0, 0, 0.55)';
  ctx.shadowBlur = 8;
  ctx.shadowOffsetX = 6;
  ctx.shadowOffsetY = 6;
  ctx.fillStyle = '#e07a5f';
  ctx.fillRect(15, 15, 60, 40);
  ctx.strokeStyle = '#3d405b';
  ctx.lineWidth = 5;
  ctx.beginPath();
  ctx.arc(120, 38, 20, 0, Math.PI * 2);
  ctx.stroke();
  ctx.shadowColor = '#3d405b';
  ctx.shadowBlur = 0;
  ctx.fillStyle = '#81b29a';
  ctx.fillRect(160, 15, 40, 40);
  ctx.restore();

  const tile = createCanvas(16, 16);
  const t = tile.getContext('2d');
  t.fillStyle = '#3d405b';
  t.fillRect(0, 0, 8, 8);
  t.fillRect(8, 8, 8, 8);
  t.fillStyle = '#f2cc8f';
  t.fillRect(8, 0, 8, 8);
  t.fillRect(0, 8, 8, 8);
  const modes = ['repeat', 'repeat-x', 'repeat-y', 'no-repeat'];
  modes.forEach((mode, i) => {
    const pattern = ctx.createPattern(tile, mode);
    ctx.save();
    ctx.translate(15 + i * 75, 80);
    ctx.fillStyle = pattern;
    ctx.fillRect(0, 0, 64, 48);
    ctx.restore();
  });
  const rotated = ctx.createPattern(tile, 'repeat');
  rotated.setTransform({ a: 1, b: 0.3, c: -0.3, d: 1, e: 0, f: 0 });
  ctx.strokeStyle = rotated;
  ctx.lineWidth = 12;
  ctx.strokeRect(222, 20, 80, 30);

  const star = new Path2D();
  for (let i = 0; i < 5; i++) {
    const a = (i * 4 * Math.PI) / 5 - Math.PI / 2;
    if (i === 0) star.moveTo(Math.cos(a) * 24, Math.sin(a) * 24);
    else star.lineTo(Math.cos(a) * 24, Math.sin(a) * 24);
  }
  star.closePath();
  const heart = new Path2D('M0 8 C -20 -10, -8 -22, 0 -10 C 8 -22, 20 -10, 0 8 Z');
  const filters = ['none', 'blur(2px)', 'grayscale(100%)', 'sepia(1)', 'hue-rotate(120deg)', 'invert(1)', 'drop-shadow(4px 4px 3px rgba(0,0,0,0.5))'];
  filters.forEach((f, i) => {
    ctx.save();
    ctx.filter = f;
    ctx.translate(30 + i * 44, 160);
    ctx.fillStyle = '#e63946';
    ctx.fill(star, 'evenodd');
    ctx.translate(0, 0);
    ctx.fillStyle = '#457b9d';
    ctx.scale(0.5, 0.5);
    ctx.fill(heart);
    ctx.restore();
  });
}

module.exports.effects = effects;
