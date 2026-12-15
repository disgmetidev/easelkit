// Writes report.pdf (two pages) and badge.svg. Run: node docs/examples/pdf.cjs
const fs = require('node:fs');
const path = require('node:path');
const { createCanvas, GlobalFonts } = require('../../packages/easelkit');

GlobalFonts.registerFromPath(path.join(__dirname, '..', '..', 'test', 'fixtures', 'fonts', 'DejaVuSans.ttf'));

const pdf = createCanvas(595, 842, 'pdf');
const ctx = pdf.getContext('2d');

const header = ctx.createLinearGradient(0, 0, 595, 0);
header.addColorStop(0, '#264653');
header.addColorStop(1, '#2a9d8f');
ctx.fillStyle = header;
ctx.fillRect(0, 0, 595, 90);
ctx.fillStyle = 'white';
ctx.font = '32px DejaVu Sans';
ctx.fillText('Quarterly report', 40, 58);

ctx.addPage();
ctx.fillStyle = '#e76f51';
ctx.beginPath();
ctx.arc(297, 300, 120, 0, Math.PI * 2);
ctx.fill();

fs.writeFileSync('report.pdf', pdf.toBuffer('application/pdf', { title: 'Quarterly report', author: 'example' }));

const svg = createCanvas(200, 80, 'svg');
const sctx = svg.getContext('2d');
sctx.fillStyle = '#f4a261';
sctx.beginPath();
sctx.roundRect(4, 4, 192, 72, 12);
sctx.fill();
sctx.fillStyle = '#264653';
sctx.font = 'bold 24px DejaVu Sans';
sctx.fillText('easelkit', 24, 50);
fs.writeFileSync('badge.svg', svg.toBuffer());

console.log('wrote report.pdf and badge.svg');
