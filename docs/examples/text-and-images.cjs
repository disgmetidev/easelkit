const fs = require('node:fs');
const path = require('node:path');
const { createCanvas, loadImage, registerFont } = require('../../packages/easelkit');

const fonts = path.join(__dirname, '..', '..', 'test', 'fixtures', 'fonts');
registerFont(path.join(fonts, 'DejaVuSans.ttf'), { family: 'DejaVu Sans' });
registerFont(path.join(fonts, 'DejaVuSans-Bold.ttf'), { family: 'DejaVu Sans', weight: 'bold' });

async function main() {
  const source = createCanvas(64, 64);
  const sctx = source.getContext('2d');
  sctx.fillStyle = '#2a9d8f';
  sctx.fillRect(0, 0, 64, 64);
  sctx.fillStyle = '#e9c46a';
  sctx.beginPath();
  sctx.arc(32, 32, 20, 0, Math.PI * 2);
  sctx.fill();

  const image = await loadImage(source.toBuffer());

  const canvas = createCanvas(400, 140);
  const ctx = canvas.getContext('2d');
  ctx.fillStyle = '#f1faee';
  ctx.fillRect(0, 0, 400, 140);
  ctx.drawImage(image, 16, 16, 108, 108);

  ctx.fillStyle = '#1d3557';
  ctx.font = 'bold 28px DejaVu Sans';
  ctx.fillText('easelkit', 140, 56);
  ctx.font = '16px DejaVu Sans';
  const line = 'Text and images';
  ctx.fillText(line, 140, 86);
  const { width } = ctx.measureText(line);
  ctx.fillRect(140, 94, width, 2);

  fs.writeFileSync(path.join(__dirname, 'text-and-images.png'), canvas.toBuffer());
}

main();
