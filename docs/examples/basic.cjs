const fs = require('node:fs');
const { createCanvas } = require('easelkit');

const canvas = createCanvas(400, 200);
const ctx = canvas.getContext('2d');

const sky = ctx.createLinearGradient(0, 0, 0, 200);
sky.addColorStop(0, '#1b2a49');
sky.addColorStop(1, '#e07a5f');
ctx.fillStyle = sky;
ctx.fillRect(0, 0, 400, 200);

ctx.fillStyle = '#f2cc8f';
ctx.beginPath();
ctx.arc(300, 70, 30, 0, Math.PI * 2);
ctx.fill();

ctx.fillStyle = '#3d405b';
ctx.beginPath();
ctx.moveTo(0, 200);
ctx.lineTo(0, 150);
ctx.lineTo(110, 90);
ctx.lineTo(210, 160);
ctx.lineTo(310, 120);
ctx.lineTo(400, 170);
ctx.lineTo(400, 200);
ctx.closePath();
ctx.fill();

fs.writeFileSync('basic.png', canvas.toBuffer('image/png'));
