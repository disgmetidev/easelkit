// Draws web-collectible-card.png with easelkit-web. All names and numbers are sample values.
// Run: node docs/examples/web/collectible-card.mjs
import { USER, page, rect, text, icon, logo, createCanvas, avatar, save } from './common.mjs';

function collectibleCard(createCanvas, avatar) {
  const ink = '#2a2620';
  const { canvas, ctx } = page(createCanvas, 600, 840, '#cdbb93');
  rect(ctx, 22, 22, 556, 796, '#ece3cc');
  text(ctx, USER, 46, 78, 32, ink, { bold: true, max: 360 });
  text(ctx, 'HP 120', 554, 78, 24, '#8c3b30', { bold: true, align: 'right' });
  rect(ctx, 46, 96, 508, 2, ink);

  rect(ctx, 46, 116, 508, 400, ink);
  ctx.drawImage(avatar, 0, 56, 512, 400, 52, 122, 496, 388);
  text(ctx, 'Rust programmer. Draws rectangles for a living.', 300, 544, 14, '#6d6655', { align: 'center' });

  const moves = [['Borrow Check', 'No data race gets past this turn.', '60'], ['Cargo Build', 'Ship it to npm and to the browser.', '90']];
  moves.forEach(([name, about, damage], i) => {
    const y = 574 + i * 92;
    rect(ctx, 46, y, 508, 1, '#b5a987');
    icon(ctx, ['shield', 'box'][i], 46, y + 16, 26, ['#8c3b30', '#3f6478'][i]);
    text(ctx, name, 82, y + 36, 22, ink, { bold: true });
    text(ctx, about, 46, y + 64, 15, '#6d6655');
    text(ctx, damage, 554, y + 50, 32, ink, { bold: true, align: 'right' });
  });
  rect(ctx, 46, 758, 508, 2, ink);
  text(ctx, '001 / 151', 46, 792, 14, '#6d6655');
  logo(ctx, 428, 772, 24, '#6d6655');
  text(ctx, 'easelkit-web', 554, 792, 14, '#6d6655', { align: 'right' });
  return canvas;
}

await save('collectible-card', collectibleCard(createCanvas, avatar));
