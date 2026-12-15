const fs = require('node:fs');
const path = require('node:path');
const { createCanvas, Path2D } = require('../../packages/easelkit');

const tile = createCanvas(16, 16);
const t = tile.getContext('2d');
t.fillStyle = '#264653';
t.fillRect(0, 0, 8, 8);
t.fillRect(8, 8, 8, 8);
t.fillStyle = '#e9c46a';
t.fillRect(8, 0, 8, 8);
t.fillRect(0, 8, 8, 8);

const canvas = createCanvas(320, 160);
const ctx = canvas.getContext('2d');
ctx.fillStyle = ctx.createPattern(tile, 'repeat');
ctx.fillRect(0, 0, 320, 160);

const heart = new Path2D('M0 8 C -20 -10, -8 -22, 0 -10 C 8 -22, 20 -10, 0 8 Z');
ctx.save();
ctx.translate(90, 90);
ctx.scale(3, 3);
ctx.shadowColor = 'rgba(0, 0, 0, 0.5)';
ctx.shadowBlur = 6;
ctx.shadowOffsetY = 4;
ctx.fillStyle = '#e76f51';
ctx.fill(heart);
ctx.restore();

ctx.save();
ctx.translate(220, 90);
ctx.scale(3, 3);
ctx.filter = 'hue-rotate(160deg) saturate(1.4)';
ctx.fillStyle = '#e76f51';
ctx.fill(heart);
ctx.restore();

const pixel = ctx.getImageData(90, 90, 1, 1).data;
console.log('pixel at heart center:', Array.from(pixel));
fs.writeFileSync(path.join(__dirname, 'effects.png'), canvas.toBuffer());
