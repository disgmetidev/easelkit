import type { Readable } from 'node:stream';
import { createCanvas, Canvas, CanvasGradient, DOMMatrix, GlobalFonts, Image, ImageData, Path2D, loadImage, registerFont, type EaselkitError, type PdfConfig } from '../../packages/easelkit';

const canvas: Canvas = createCanvas(200, 100);
const ctx = canvas.getContext('2d');
const gradient: CanvasGradient = ctx.createLinearGradient(0, 0, 200, 0);
gradient.addColorStop(0, 'red');
ctx.fillStyle = gradient;
ctx.fillRect(0, 0, 200, 100);
ctx.globalCompositeOperation = 'multiply';
ctx.roundRect(0, 0, 10, 10, [4, 2]);

const png: Buffer = canvas.toBuffer('image/png', { compressionLevel: 9 });
const jpeg: Promise<Buffer> = canvas.encode('image/jpeg', { quality: 0.8 });
const url: string = canvas.toDataURL('image/jpeg', 0.5);
canvas.toBuffer((err, buf) => {
  if (err) throw err;
  buf.length;
});
const none: null = canvas.getContext('webgl');

try {
  canvas.toBuffer('raw');
} catch (err) {
  console.log((err as EaselkitError).code);
}

// @ts-expect-error unknown composite operation
ctx.globalCompositeOperation = 'plus';
// @ts-expect-error unknown mime type
canvas.toBuffer('image/gif');

registerFont('font.ttf', { family: 'Custom', weight: 'bold' });
GlobalFonts.registerFromPath('font.ttf', 'Alias');
ctx.font = '20px Custom';
ctx.textAlign = 'center';
ctx.fillText('hi', 10, 10, 50);
const widthPx: number = ctx.measureText('hi').width;
const img: Promise<Image> = loadImage('x.png', { headers: { a: 'b' } });
const family: string | undefined = GlobalFonts.families[0]?.family;
img.then((i) => {
  ctx.drawImage(i, 0, 0);
  ctx.drawImage(i, 0, 0, 10, 10);
  ctx.drawImage(i, 0, 0, 4, 4, 0, 0, 10, 10);
  ctx.drawImage(canvas, 1, 2);
});
const path = new Path2D('M0 0 L10 10');
path.addPath(new Path2D(), new DOMMatrix().translate(1, 2));
ctx.fill(path, 'evenodd');
ctx.stroke(path);
ctx.clip(path);
const hit: boolean = ctx.isPointInPath(path, 1, 1) && ctx.isPointInStroke(1, 1);
const m: DOMMatrix = ctx.getTransform();
ctx.setTransform(m);
ctx.setTransform({ a: 2, d: 2 });
ctx.shadowColor = 'red';
ctx.shadowBlur = 4;
ctx.filter = 'blur(2px)';
const pattern = ctx.createPattern(canvas, 'repeat-x');
pattern.setTransform(new DOMMatrix([1, 0, 0, 1, 0, 0]));
ctx.fillStyle = pattern;
const data: ImageData = ctx.getImageData(0, 0, 2, 2);
const bytes: Uint8ClampedArray = data.data;
ctx.putImageData(new ImageData(bytes, 2), 0, 0, 0, 0, 1, 1);
// @ts-expect-error unknown repetition
ctx.createPattern(canvas, 'tile');
// @ts-expect-error drawImage needs a destination
ctx.drawImage(canvas);
// @ts-expect-error unknown baseline
ctx.textBaseline = 'center';

const pdfCanvas = createCanvas(100, 100, 'pdf');
pdfCanvas.getContext('2d').addPage(50, 50);
const pdfBytes: Buffer = pdfCanvas.toBuffer('application/pdf', { title: 't', creationDate: new Date() });
const pdfStream: Readable = pdfCanvas.createPDFStream({ author: 'a' });
const svgBytes: Buffer = createCanvas(10, 10, 'svg').toBuffer('image/svg+xml');
const pdfConfig: PdfConfig = { keywords: 'k', modDate: new Date() };
// @ts-expect-error unknown canvas type
createCanvas(10, 10, 'gif');
// @ts-expect-error pdf metadata must be strings
pdfCanvas.toBuffer('application/pdf', { title: 5 });

export { widthPx, family, hit, png, jpeg, url, none, pdfBytes, pdfStream, svgBytes, pdfConfig };

import { rankCard, welcomeCard, boostCard, levelUpCard, toAttachment, wrapText, type Attachment } from '../../packages/easelkit/discord';
async function discordUsage(): Promise<Attachment> {
  const card = await rankCard({ username: 'a', level: 1, xp: 1, requiredXp: 2 });
  wrapText(card.getContext('2d'), 'text', 100, { maxLines: 2 });
  // @ts-expect-error requiredXp is required
  await rankCard({ username: 'a', level: 1, xp: 1 });
  await welcomeCard({ username: 'a', serverName: 'x', memberCount: 3 });
  await boostCard({ username: 'a', boosts: 2, tier: 1 });
  await levelUpCard({ username: 'a', level: 3, reward: 'role' });
  // @ts-expect-error level is required
  await levelUpCard({ username: 'a' });
  return toAttachment(card, 'rank.png');
}
export { discordUsage };
