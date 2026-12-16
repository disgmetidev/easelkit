// Draws web-season-summary.png with easelkit-web. All names and numbers are sample values.
// Run: node docs/examples/web/season-summary.mjs
import { C, page, rect, panel, text, icon, createCanvas, save } from './common.mjs';

function seasonSummary(createCanvas) {
  const { canvas, ctx } = page(createCanvas, 1000, 440);
  text(ctx, 'Season 4', 24, 44, 24, C.text, { bold: true });
  icon(ctx, 'trophy', 944, 30, 32, C.gold);
  text(ctx, 'Score per match and results', 24, 70, 14, C.muted);

  panel(ctx, 24, 92, 630, 324);
  const scores = [42, 55, 48, 61, 58, 73, 66, 80, 62, 78, 90, 84, 88, 96];
  for (const level of [0, 25, 50, 75, 100]) {
    const y = 384 - level * 2.6;
    rect(ctx, 74, y, 556, 1, C.line);
    text(ctx, `${level}`, 64, y + 4, 11, C.muted, { align: 'right' });
  }
  ctx.beginPath();
  scores.forEach((v, i) => ctx.lineTo(84 + i * 41, 384 - v * 2.6));
  ctx.strokeStyle = C.blue;
  ctx.lineWidth = 2;
  ctx.stroke();
  scores.forEach((v, i) => rect(ctx, 81 + i * 41, 381 - v * 2.6, 6, 6, C.text));

  panel(ctx, 670, 92, 306, 324);
  const results = [['Wins', 268, C.green], ['Losses', 121, C.red], ['Draws', 29, C.silver]];
  results.forEach(([label, count, color], i) => {
    const y = 130 + i * 70;
    icon(ctx, ['trophy', 'cross', 'equals'][i], 692, y - 16, 20, color);
    text(ctx, label, 722, y, 14, C.muted);
    text(ctx, `${count}`, 954, y, 18, C.text, { bold: true, align: 'right' });
    rect(ctx, 692, y + 14, 262, 10, C.line);
    rect(ctx, 692, y + 14, (262 * count) / 418, 10, color);
  });
  rect(ctx, 692, 344, 262, 1, C.line);
  text(ctx, 'Total', 692, 378, 14, C.muted);
  text(ctx, '418', 954, 378, 18, C.text, { bold: true, align: 'right' });
  return canvas;
}

await save('season-summary', seasonSummary(createCanvas));
